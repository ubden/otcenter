//! Accounts and access lists, written in the language of Windows for them (SDDL).

use std::{
    env,
    ffi::{OsStr, c_void},
    fs, io,
    os::windows::{
        ffi::OsStrExt,
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Component, Path, PathBuf, Prefix},
    ptr::{null, null_mut},
};

use sha1::{Digest, Sha1};
use windows_sys::Win32::{
    Foundation::{ERROR_NOT_ALL_ASSIGNED, GetLastError, LUID, LocalFree},
    Security::{
        ACL, AdjustTokenPrivileges,
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            ConvertStringSidToSidW, EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW,
            ProgressInvokeNever, SDDL_REVISION_1, SE_FILE_OBJECT, SetEntriesInAclW,
            SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_W, TreeResetNamedSecurityInfoW,
        },
        CheckTokenMembership, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl,
        GetSecurityDescriptorOwner, GetTokenInformation, LUID_AND_ATTRIBUTES,
        LookupPrivilegeValueW, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
        PSECURITY_DESCRIPTOR, PSID, SE_PRIVILEGE_ENABLED, SECURITY_ATTRIBUTES,
        SUB_CONTAINERS_AND_OBJECTS_INHERIT, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
        TOKEN_USER, TokenUser,
    },
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, DELETE, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_EXECUTE,
        FILE_GENERIC_READ, FILE_GENERIC_WRITE, GetFileInformationByHandle,
    },
    System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    },
};

/// Reading and writing, but not making another pipe of the same name (`0x4`): with that
/// right a client could pass itself off as the service.
pub const PIPE_RIGHTS: u32 = 0x0012_019B;

/// The account that Windows keeps for the service of this name, whether it is installed or not.
pub fn service_sid(name: &str) -> String {
    let name: Vec<u8> = name
        .to_uppercase()
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let hash = Sha1::digest(&name);
    let parts = hash.as_chunks::<4>().0.iter().map(|part| {
        let number = u32::from_le_bytes(*part);
        format!("-{number}")
    });
    format!("S-1-5-80{}", parts.collect::<String>())
}

/// A folder for one account and the administrators, with everything below it. What the folder
/// above allows does not count here. LocalSystem is one of the administrators.
pub fn folder_list(account: &str) -> String {
    format!("O:BAD:PAI(A;OICI;FA;;;BA)(A;OICI;FA;;;{account})")
}

/// A named pipe that only one account and the administrators can open.
pub fn pipe_list(client: &str) -> String {
    format!("D:P(A;;FA;;;BA)(A;;{PIPE_RIGHTS:#x};;;{client})")
}

/// What Windows gives every service, and one account that may also start it.
pub fn service_list(starter: &str) -> String {
    format!(
        "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)\
         (A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)(A;;LCRP;;;{starter})"
    )
}

pub(crate) fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

pub(crate) fn checked(ok: i32) -> io::Result<()> {
    match ok {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

fn from_code(code: u32) -> io::Result<()> {
    match code {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

/// Memory that Windows has made for us.
pub(crate) struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: made by a function that asks for `LocalFree`, and freed only here.
        unsafe { LocalFree(self.0) };
    }
}

/// An access list in the form that Windows works with.
pub struct Descriptor(Local);

// SAFETY: the memory is only read after it was made.
unsafe impl Send for Descriptor {}
// SAFETY: as above.
unsafe impl Sync for Descriptor {}

impl Descriptor {
    pub fn of(list: &str) -> io::Result<Self> {
        let mut made = null_mut();
        // SAFETY: the text ends with a zero; the length is not wanted.
        checked(unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide(list).as_ptr(),
                SDDL_REVISION_1,
                &mut made,
                null_mut(),
            )
        })?;
        Ok(Self(Local(made)))
    }

    pub fn raw(&self) -> PSECURITY_DESCRIPTOR {
        self.0.0
    }

    /// For making something with this list. Valid for as long as `self`.
    pub fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.raw(),
            bInheritHandle: 0,
        }
    }

    fn parts(&self) -> io::Result<(PSID, *mut ACL)> {
        let (mut owner, mut list) = (null_mut(), null_mut());
        let (mut is_there, mut is_default) = (0, 0);
        // SAFETY: the descriptor is valid, and what is returned points into it.
        unsafe {
            checked(GetSecurityDescriptorOwner(
                self.raw(),
                &mut owner,
                &mut is_default,
            ))?;
            checked(GetSecurityDescriptorDacl(
                self.raw(),
                &mut is_there,
                &mut list,
                &mut is_default,
            ))?;
        }
        Ok((owner, list))
    }
}

/// A link to another place, such as a junction.
fn is_link(path: &Path) -> io::Result<bool> {
    Ok(path.symlink_metadata()?.file_type().is_symlink())
}

/// Whether a file lies only here: it is no link, and has no other name somewhere else.
pub fn is_only_here(file: &Path) -> io::Result<bool> {
    let opened = fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(file)?;
    let mut about = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the file is open and the memory is ours.
    checked(unsafe { GetFileInformationByHandle(opened.as_raw_handle(), &mut about) })?;
    Ok(about.nNumberOfLinks == 1 && !opened.metadata()?.file_type().is_symlink())
}

/// A file that has another name somewhere else, below a folder. Its access list belongs to the
/// other name as well: whoever may write here could get a program of Windows that way.
fn shared_with_elsewhere(folder: &Path) -> io::Result<Option<PathBuf>> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let (path, kind) = (entry.path(), entry.file_type()?);
        if kind.is_dir() {
            if let Some(found) = shared_with_elsewhere(&path)? {
                return Ok(Some(found));
            }
        } else if kind.is_file() && !is_only_here(&path)? {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

/// Why a service must not get rights on a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Harm {
    /// It is a whole disk.
    Disk,
    /// It is on another computer, which does not know the account.
    Network,
    /// It is this folder or holds it: Windows, programs or the files of all people.
    Holds(PathBuf),
    /// It lies in this folder: Windows or programs.
    Within(PathBuf),
}

/// Whether a path begins with the name of another computer.
pub fn is_network(path: &Path) -> bool {
    let Some(Component::Prefix(start)) = path.components().next() else {
        return false;
    };
    matches!(start.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
}

/// The place that a path leads to, in small letters. Links are followed, also above a folder
/// that is not there yet. `None` on another computer.
fn real(path: &Path) -> Option<PathBuf> {
    let here = |path: PathBuf| (!is_network(&path)).then_some(path);
    let path = here(std::path::absolute(path).unwrap_or_else(|_| path.into()))?;
    let found = path.ancestors().find_map(|above| {
        let rest = path.strip_prefix(above).ok()?;
        Some(fs::canonicalize(above).ok()?.join(rest))
    });
    let found = here(found.unwrap_or(path))?;
    let text = found.to_string_lossy().to_lowercase();
    Some(text.trim_start_matches(r"\\?\").into())
}

/// Looks whether the rights of a folder may be changed for a service at all. `own` are the
/// folders with programs of OTCenter.
pub fn harm(folder: &Path, own: &[PathBuf]) -> Option<Harm> {
    let Some(folder) = real(folder) else {
        return Some(Harm::Network);
    };
    if folder.parent().is_none() {
        return Some(Harm::Disk);
    }
    let of = |names: &[&str]| -> Vec<PathBuf> {
        let found = names.iter().filter_map(env::var_os);
        found.map(PathBuf::from).collect()
    };
    let with_real = |p: &Path| Some((p.to_owned(), real(p)?));
    let programs = [
        own,
        &of(&["SystemRoot", "ProgramFiles", "ProgramFiles(x86)"]),
    ]
    .concat();
    let programs: Vec<_> = programs.iter().filter_map(|p| with_real(p)).collect();
    // The folder above has the files of each person.
    let people = of(&["ProgramData", "PUBLIC"]);
    let people = people.iter().flat_map(|p| [p.parent().unwrap_or(p), p]);
    let mut all = programs.iter().cloned().chain(people.filter_map(with_real));
    if let Some((place, _)) = all.find(|(_, at)| at.starts_with(&folder)) {
        return Some(Harm::Holds(place));
    }
    // The nearest one counts, and Windows before a program that somebody has put beside it.
    let around = programs.iter().filter(|(_, at)| folder.starts_with(at));
    let nearest = around.max_by_key(|(_, at)| at.components().count());
    nearest.map(|(place, _)| Harm::Within(place.clone()))
}

/// Gives a folder and everything in it to one account and the administrators. Whoever could
/// reach it before cannot do so afterwards, also not as the owner of a file in it.
pub fn keep_for(folder: &Path, account: &str) -> io::Result<()> {
    let refused = |text: String| io::Error::new(io::ErrorKind::InvalidInput, text);
    if is_link(folder)? {
        return Err(refused("the folder is a link to another place".into()));
    }
    if let Some(file) = shared_with_elsewhere(folder)? {
        let file = file.display();
        return Err(refused(format!(
            "{file} has a second name in another place"
        )));
    }
    // Without these an administrator cannot take over what somebody else has locked.
    for privilege in ["SeTakeOwnershipPrivilege", "SeRestorePrivilege"] {
        enable(privilege)?;
    }
    let made = Descriptor::of(&folder_list(account))?;
    let (owner, list) = made.parts()?;
    let what = OWNER_SECURITY_INFORMATION
        | DACL_SECURITY_INFORMATION
        | PROTECTED_DACL_SECURITY_INFORMATION;
    // SAFETY: the text ends with a zero; owner and list live as long as `made`.
    from_code(unsafe {
        TreeResetNamedSecurityInfoW(
            wide(folder).as_ptr(),
            SE_FILE_OBJECT,
            what,
            owner,
            null_mut(),
            list,
            null(),
            0,
            None,
            ProgressInvokeNever,
            null(),
        )
    })
}

/// Lets one more account read, write and delete in a folder. Everything else stays.
pub fn let_in(folder: &Path, account: &str) -> io::Result<()> {
    let mut sid = null_mut();
    // SAFETY: the text ends with a zero.
    checked(unsafe { ConvertStringSidToSidW(wide(account).as_ptr(), &mut sid) })?;
    let sid = Local(sid);
    let (_descriptor, now) = list_on(folder)?;
    let rights = FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE;
    let more = EXPLICIT_ACCESS_W {
        grfAccessPermissions: rights,
        grfAccessMode: GRANT_ACCESS,
        grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
        Trustee: TRUSTEE_W {
            TrusteeForm: TRUSTEE_IS_SID,
            ptstrName: sid.0.cast(),
            ..Default::default()
        },
    };
    let mut list = null_mut();
    // SAFETY: all of these outlive the calls.
    unsafe {
        from_code(SetEntriesInAclW(1, &more, now, &mut list))?;
        let list = Local(list.cast());
        from_code(SetNamedSecurityInfoW(
            wide(folder).as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            list.0.cast(),
            null(),
        ))
    }
}

/// The access list of a file or folder, which is null when everybody may do everything. It is
/// valid for as long as the first value lives.
pub(crate) fn list_on(path: &Path) -> io::Result<(Local, *mut ACL)> {
    let (mut list, mut descriptor) = (null_mut(), null_mut());
    // SAFETY: the text ends with a zero; the list points into the descriptor.
    from_code(unsafe {
        GetNamedSecurityInfoW(
            wide(path).as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut list,
            null_mut(),
            &mut descriptor,
        )
    })?;
    Ok((Local(descriptor), list))
}

fn own_token(access: u32) -> io::Result<OwnedHandle> {
    let mut token = null_mut();
    // SAFETY: the handle of the own process needs no closing; the other one is closed only by
    // the value that is returned.
    unsafe {
        checked(OpenProcessToken(GetCurrentProcess(), access, &mut token))?;
        Ok(OwnedHandle::from_raw_handle(token))
    }
}

fn enable(privilege: &str) -> io::Result<()> {
    let token = own_token(TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY)?;
    let mut id = LUID::default();
    // SAFETY: the text ends with a zero; the earlier state is not wanted.
    unsafe {
        checked(LookupPrivilegeValueW(
            null(),
            wide(privilege).as_ptr(),
            &mut id,
        ))?;
        let wanted = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: id,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        let token = token.as_raw_handle();
        checked(AdjustTokenPrivileges(
            token,
            0,
            &wanted,
            0,
            null_mut(),
            null_mut(),
        ))?;
        match GetLastError() {
            ERROR_NOT_ALL_ASSIGNED => {
                Err(io::Error::from_raw_os_error(ERROR_NOT_ALL_ASSIGNED as i32))
            }
            _ => Ok(()),
        }
    }
}

/// Whether this program has the rights of an administrator now. Being "elevated" is not the
/// same: that also goes for service accounts that may do much less.
pub fn is_administrator() -> bool {
    let mut sid = null_mut();
    let mut is_member = 0;
    // SAFETY: the text ends with a zero, the SID is freed at the end. Without a token the
    // rights of this thread count.
    unsafe {
        if ConvertStringSidToSidW(wide("S-1-5-32-544").as_ptr(), &mut sid) == 0 {
            return false;
        }
        let sid = Local(sid);
        CheckTokenMembership(null_mut(), sid.0, &mut is_member) != 0 && is_member != 0
    }
}

pub(crate) fn text_of(sid: PSID) -> io::Result<String> {
    let mut text = null_mut();
    // SAFETY: the caller has a valid SID; the text ends with a zero and is freed at the end.
    unsafe {
        checked(ConvertSidToStringSidW(sid, &mut text))?;
        let _kept = Local(text.cast());
        Ok(String::from_utf16_lossy(until_zero(text)))
    }
}

/// # Safety
/// The text has to end with a zero, and to live longer than what is returned.
pub(crate) unsafe fn until_zero<'a>(text: *const u16) -> &'a [u16] {
    // SAFETY: nothing behind the zero is touched.
    unsafe {
        let length = (0..).take_while(|n| *text.add(*n) != 0).count();
        std::slice::from_raw_parts(text, length)
    }
}

/// Who owns a file or folder. Whoever makes one owns it.
pub fn owner(path: &Path) -> io::Result<String> {
    let (mut sid, mut descriptor) = (null_mut(), null_mut());
    // SAFETY: the text ends with a zero; the owner points into the descriptor.
    from_code(unsafe {
        GetNamedSecurityInfoW(
            wide(path).as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &mut sid,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        )
    })?;
    let _descriptor = Local(descriptor);
    text_of(sid)
}

/// The account this program runs as.
pub fn own_sid() -> io::Result<String> {
    sid_in(&own_token(TOKEN_QUERY)?)
}

/// The account another program runs as. Windows does not tell everybody.
pub fn sid_of(process: u32) -> io::Result<String> {
    let mut token = null_mut();
    // SAFETY: both handles are closed by the values that take them.
    let token = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if process.is_null() {
            return Err(io::Error::last_os_error());
        }
        let process = OwnedHandle::from_raw_handle(process);
        checked(OpenProcessToken(
            process.as_raw_handle(),
            TOKEN_QUERY,
            &mut token,
        ))?;
        OwnedHandle::from_raw_handle(token)
    };
    sid_in(&token)
}

fn sid_in(token: &OwnedHandle) -> io::Result<String> {
    // Aligned for the structure at its beginning; the SID lies behind it.
    let mut about = [0u64; 32];
    let mut length = 0;
    // SAFETY: the buffer and its length belong together, and it holds the structure when the
    // call succeeds.
    unsafe {
        checked(GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            about.as_mut_ptr().cast(),
            size_of_val(&about) as u32,
            &mut length,
        ))?;
        let user: &TOKEN_USER = &*about.as_ptr().cast();
        text_of(user.User.Sid)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use windows_sys::Win32::Security::Authorization::ConvertSecurityDescriptorToStringSecurityDescriptorW;

    use super::*;

    /// Owner and access list of a file as text.
    pub(crate) fn list_of(path: &Path) -> String {
        let what = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
        let (mut descriptor, mut text) = (null_mut(), null_mut());
        let mut length = 0;
        unsafe {
            let got = GetNamedSecurityInfoW(
                wide(path).as_ptr(),
                SE_FILE_OBJECT,
                what,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
                &mut descriptor,
            );
            from_code(got).unwrap();
            let descriptor = Local(descriptor);
            checked(ConvertSecurityDescriptorToStringSecurityDescriptorW(
                descriptor.0,
                SDDL_REVISION_1,
                what,
                &mut text,
                &mut length,
            ))
            .unwrap();
            let kept = Local(text.cast());
            let text = std::slice::from_raw_parts(kept.0.cast::<u16>(), length as usize);
            let text = String::from_utf16_lossy(text);
            text.trim_end_matches('\0').into()
        }
    }

    pub(crate) fn join(link: &Path, to: &Path) {
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([link, to])
            .output();
        assert!(made.unwrap().status.success());
    }

    #[test]
    fn the_account_of_a_service_follows_from_its_name() {
        // Known from every Windows.
        let known = "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464";
        assert_eq!(service_sid("TrustedInstaller"), known);
        assert_eq!(service_sid("trustedinstaller"), known);
        assert_ne!(service_sid(crate::SERVER), service_sid(crate::CARDS));
    }

    #[test]
    fn lists_name_only_one_account_and_the_administrators() {
        let account = service_sid(crate::SERVER);
        assert_eq!(
            folder_list(&account),
            format!("O:BAD:PAI(A;OICI;FA;;;BA)(A;OICI;FA;;;{account})")
        );
        assert_eq!(
            pipe_list(&account),
            format!("D:P(A;;FA;;;BA)(A;;0x12019b;;;{account})")
        );
        assert_eq!(PIPE_RIGHTS & 0x4, 0, "no second pipe of this name");
        let service = service_list(&account);
        // Asking for the state and starting. Not stopping (WP) and not changing (DC).
        assert!(service.ends_with(&format!("(A;;LCRP;;;{account})")));
        for list in [folder_list(&account), pipe_list(&account), service] {
            Descriptor::of(&list).unwrap();
            // Everyone, users, authenticated users.
            assert!(["WD)", "BU)", "AU)"].iter().all(|w| !list.contains(w)));
        }
        assert!(Descriptor::of("D:(nonsense)").is_err());
    }

    #[test]
    fn this_program_knows_its_account() {
        assert!(own_sid().unwrap().starts_with("S-1-5-"));
        assert_eq!(sid_of(std::process::id()).unwrap(), own_sid().unwrap());
        assert!(sid_of(0).is_err());
    }

    #[test]
    fn windows_and_the_programs_are_never_opened_to_a_service() {
        let at = |name: &str| PathBuf::from(env::var_os(name).unwrap());
        let own = [PathBuf::from(r"D:\OTCenter\programs")];
        let get = |folder: &Path| harm(folder, &own);
        let (windows, files) = (at("SystemRoot"), at("ProgramFiles"));
        let people = at("PUBLIC").parent().unwrap().to_owned();
        for (bad, why) in [
            (PathBuf::from(r"C:\"), Harm::Disk),
            (PathBuf::from(r"D:\"), Harm::Disk),
            (r"\\nas\yedek".into(), Harm::Network),
            ("//nas/yedek".into(), Harm::Network),
            (windows.clone(), Harm::Holds(windows.clone())),
            (windows.join("System32"), Harm::Within(windows.clone())),
            (
                windows.join(r"not there\..\new"),
                Harm::Within(windows.clone()),
            ),
            (files.clone(), Harm::Holds(files.clone())),
            (files.join(r"Other\not there yet"), Harm::Within(files)),
            (at("ProgramData"), Harm::Holds(at("ProgramData"))),
            (at("PUBLIC"), Harm::Holds(at("PUBLIC"))),
            (people.clone(), Harm::Holds(people)),
            (own[0].clone(), Harm::Holds(own[0].clone())),
            (r"D:\OTCenter".into(), Harm::Holds(own[0].clone())),
            (own[0].join("data"), Harm::Within(own[0].clone())),
        ] {
            assert_eq!(get(&bad), Some(why), "{}", bad.display());
        }
        // A program that was put beside those of Windows opens nothing there.
        let system = windows.join("System32");
        let beside = harm(&system, std::slice::from_ref(&windows));
        assert_eq!(beside, Some(Harm::Within(windows)));

        let dir = tempfile::tempdir().unwrap();
        for fine in [
            dir.path(),
            Path::new("relative"),
            Path::new(r"D:\Yedek"),
            Path::new(r"D:\OTCenter\programs\..\data"),
            &at("ProgramData").join(r"OTCenter\backups"),
        ] {
            assert_eq!(get(fine), None, "{}", fine.display());
        }
        // Not by a detour either.
        let link = dir.path().join("link");
        join(&link, &at("ProgramFiles"));
        assert_eq!(get(&link), Some(Harm::Holds(at("ProgramFiles"))));
        assert_eq!(
            get(&link.join("new")),
            Some(Harm::Within(at("ProgramFiles")))
        );
    }

    #[test]
    fn a_file_with_a_second_name_stops_everything() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, other) = (dir.path().join("data"), dir.path().join("program.exe"));
        fs::create_dir_all(folder.join("backups/a")).unwrap();
        fs::write(&other, "x").unwrap();
        fs::write(folder.join("backups/a/x"), "x").unwrap();
        assert_eq!(shared_with_elsewhere(&folder).unwrap(), None);
        let second = folder.join("backups/a/y");
        fs::hard_link(&other, &second).unwrap();
        let before = list_of(&other);
        assert_eq!(shared_with_elsewhere(&folder).unwrap(), Some(second));
        let e = keep_for(&folder, &service_sid(crate::SERVER)).unwrap_err();
        assert!(e.to_string().contains("second name"), "{e}");
        assert_eq!(list_of(&other), before);
    }

    #[test]
    fn a_folder_is_taken_away_from_everybody_else() {
        if !is_administrator() {
            eprintln!("not tried: needs administrator rights");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let (folder, other) = (dir.path().join("data"), dir.path().join("other"));
        fs::create_dir_all(folder.join("backups/a")).unwrap();
        fs::create_dir_all(&other).unwrap();
        let (key, deep, foreign) = (
            folder.join("master.key"),
            folder.join("backups/a/x"),
            other.join("y"),
        );
        for file in [&key, &deep, &foreign] {
            fs::write(file, "x").unwrap();
        }
        // Somebody was let in before.
        for path in [&folder, &key, &deep, &foreign] {
            let_in(path, "S-1-1-0").unwrap();
            assert!(list_of(path).contains(";;;WD)"), "{}", list_of(path));
        }
        let link = folder.join("link");
        join(&link, &other);
        let before = list_of(&foreign);

        let account = service_sid(crate::SERVER);
        assert!(keep_for(&link, &account).is_err(), "a link is refused");
        keep_for(&folder, &account).unwrap();
        for path in [&folder, &key, &deep] {
            let list = list_of(path);
            assert!(list.starts_with("O:BA"), "{list}");
            assert_eq!(owner(path).unwrap(), "S-1-5-32-544");
            assert!(list.contains(&format!(";FA;;;{account})")), "{list}");
            assert!(list.contains(";FA;;;BA)"), "{list}");
            assert_eq!(list.matches("(A;").count(), 2, "{list}");
        }
        assert!(list_of(&folder).contains("D:P"), "nothing from above");
        assert_eq!(list_of(&foreign), before, "links are not followed");

        // What is made later belongs to them as well.
        let new = folder.join("backups/new");
        fs::write(&new, "x").unwrap();
        assert_eq!(list_of(&new).matches("(A;").count(), 2);

        // One more account in another folder, and nobody loses anything.
        let_in(&other, &account).unwrap();
        let list = list_of(&foreign);
        assert!(list.contains(&account) && list.contains(";;;WD)"), "{list}");
    }
}
