//! Where a folder or a program really is, and who else could put another one in its place.

use std::{
    ffi::{OsStr, OsString},
    fs::{self, File},
    io,
    os::windows::{
        ffi::OsStringExt,
        fs::OpenOptionsExt,
        io::{AsRawHandle, RawHandle},
    },
    path::{Path, PathBuf},
    ptr::null_mut,
};

use windows_sys::{
    Win32::{
        Security::{
            ACCESS_ALLOWED_ACE, DACL_SECURITY_INFORMATION, GetAce, INHERIT_ONLY_ACE,
            PROTECTED_DACL_SECURITY_INFORMATION, SetKernelObjectSecurity,
        },
        Storage::FileSystem::{
            CreateDirectoryW, DELETE, FILE_DELETE_CHILD, FILE_FLAG_BACKUP_SEMANTICS,
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ, FILE_NAME_NORMALIZED, FILE_SHARE_READ,
            FILE_SHARE_WRITE, GetFinalPathNameByHandleW, WRITE_DAC, WRITE_OWNER,
        },
        System::{Com::CoTaskMemFree, SystemServices::ACCESS_ALLOWED_ACE_TYPE},
        UI::Shell::{FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86, SHGetKnownFolderPath},
    },
    core::GUID,
};

use crate::{
    PREVIOUS,
    access::{
        Descriptor, checked, folder_list, list_on, own_sid, owner, text_of, until_zero, wide,
    },
    warn,
};

/// A folder that stays where it is for as long as this lives: Windows neither renames it nor
/// a folder above it. So what was looked at is also what is changed.
pub struct Held {
    folder: File,
    path: PathBuf,
}

impl Held {
    /// A folder that is a link itself is refused. Links above it are followed.
    pub fn open(folder: &Path) -> io::Result<Self> {
        let opened = File::options()
            .access_mode(FILE_GENERIC_READ | WRITE_DAC)
            // Without the right for others to delete it, which also stands for renaming.
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(folder)?;
        let refused = |text: &str| Err(io::Error::new(io::ErrorKind::InvalidInput, text));
        let kind = opened.metadata()?.file_type();
        if kind.is_symlink() {
            return refused("the folder is a link to another place");
        }
        if !kind.is_dir() {
            return refused("this is not a folder");
        }
        Ok(Self {
            path: path_of(opened.as_raw_handle())?,
            folder: opened,
        })
    }

    /// Where the folder really is, without any link.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Leaves the folder to one account and the administrators, but nothing in it changes. From
    /// here on nobody else can put anything into it.
    pub fn close_for(&self, account: &str) -> io::Result<()> {
        let list = Descriptor::of(&folder_list(account))?;
        let what = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
        // SAFETY: the folder is open with the right for this, and the list is valid.
        checked(unsafe { SetKernelObjectSecurity(self.folder.as_raw_handle(), what, list.raw()) })
    }
}

/// Makes a folder that belongs to one account and the administrators from its first moment.
/// One that is there already stays as it is.
pub fn make_for(folder: &Path, account: &str) -> io::Result<()> {
    if let Some(above) = folder.parent() {
        fs::create_dir_all(above)?;
    }
    let list = Descriptor::of(&folder_list(account))?;
    // SAFETY: the text ends with a zero, and the list outlives the call.
    match checked(unsafe { CreateDirectoryW(wide(folder).as_ptr(), &list.attributes()) }) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        made => made,
    }
}

fn path_of(opened: RawHandle) -> io::Result<PathBuf> {
    let mut text = vec![0; 300];
    loop {
        // SAFETY: the buffer and its length belong together.
        let length = unsafe {
            GetFinalPathNameByHandleW(
                opened,
                text.as_mut_ptr(),
                text.len() as u32,
                FILE_NAME_NORMALIZED,
            )
        } as usize;
        match length {
            0 => return Err(io::Error::last_os_error()),
            // With the zero at the end, when there was not enough room.
            more if more > text.len() => text.resize(more, 0),
            length => return Ok(usual(OsString::from_wide(&text[..length]).into())),
        }
    }
}

/// Without the beginning that only programs write.
fn usual(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{share}").into();
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => rest.into(),
        _ => path,
    }
}

/// Asks Windows itself: the variable `ProgramFiles` could have been changed by somebody.
fn known_folder(id: &GUID) -> Option<PathBuf> {
    let mut text = null_mut();
    // SAFETY: Windows makes the text, which ends with a zero and is freed here in every case.
    unsafe {
        let got = SHGetKnownFolderPath(id, 0, null_mut(), &mut text);
        let path = (got == 0).then(|| OsString::from_wide(until_zero(text)).into());
        CoTaskMemFree(text.cast());
        path
    }
}

/// The real path of a program that lies below "Program Files", where only administrators can
/// change something.
pub fn in_program_files(program: &Path) -> Option<PathBuf> {
    let real = |path: PathBuf| Some(usual(fs::canonicalize(path).ok()?));
    let program = real(program.into())?;
    let folders = [&FOLDERID_ProgramFiles, &FOLDERID_ProgramFilesX86];
    let mut folders = folders.into_iter().filter_map(known_folder);
    folders
        .any(|dir| real(dir).is_some_and(|dir| is_below(&program, &dir)))
        .then_some(program)
}

fn is_below(path: &Path, dir: &Path) -> bool {
    let lower = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    lower(path).starts_with(lower(dir))
}

/// The folder of the installation that a program belongs to. The programs from before an update
/// lie in a folder in it, and the services run from there while the others are replaced.
pub fn home(program: &Path) -> Option<&Path> {
    let folder = program.parent()?;
    let is_previous = |name: &OsStr| name.eq_ignore_ascii_case(PREVIOUS);
    match folder.file_name().is_some_and(is_previous) {
        true => folder.parent(),
        false => Some(folder),
    }
}

/// Whoever can change the program gets the rights of the service, and its account cannot open
/// the folders of a person.
pub fn warn_about_place(program: &Path) {
    if in_program_files(program).is_none() {
        let at = program.display();
        warn(
            format_args!(
                "Uyarı: {at} \"Program Files\" altında değil. Bu dosyayı değiştirebilen herkes hizmetin haklarını alır; \
                 bir kullanıcının klasöründeki programı ise hizmet açamayabilir."
            ),
            format_args!(
                "Warning: {at} is not below \"Program Files\". Whoever can change this file gets the rights of the service, \
                 and the service may be unable to open a program in the folder of a person."
            ),
        );
    }
}

/// The folder above this one that an ordinary person can rename or empty, and so put another
/// one in its place.
pub fn movable_by_others(folder: &Path) -> Option<PathBuf> {
    let own = own_sid().ok()?;
    let mut above = folder.ancestors().skip(1).filter(|at| at.is_dir());
    above
        .find(|at| {
            let away = match at.parent() {
                Some(_) => DELETE,
                // Nobody renames a whole disk.
                None => 0,
            };
            let rights = away | FILE_DELETE_CHILD | WRITE_DAC | WRITE_OWNER;
            others_may(at, rights, &own).unwrap_or(false)
        })
        .map(Into::into)
}

/// Whether anybody but Windows, its services, the administrators and this person has one of
/// these rights on a folder. A list that takes a right away again is not understood.
fn others_may(folder: &Path, rights: u32, own: &str) -> io::Result<bool> {
    let is_known = |sid: &str| {
        // Services, and what an app may do: that never goes beyond the rights of its person.
        let is_nobody = ["S-1-5-80-", "S-1-15-"].iter().any(|s| sid.starts_with(s));
        is_nobody || ["S-1-5-18", "S-1-5-32-544", own].contains(&sid)
    };
    // The owner can always give himself the rest.
    if !is_known(&owner(folder)?) {
        return Ok(true);
    }
    let (_kept, list) = list_on(folder)?;
    if list.is_null() {
        return Ok(true);
    }
    // SAFETY: the list is valid for as long as `_kept`, and Windows gives its entries out one
    // by one. The kind says how an entry is built; its account begins at `SidStart`.
    unsafe {
        for n in 0..(*list).AceCount.into() {
            let mut entry = null_mut();
            checked(GetAce(list, n, &mut entry))?;
            let entry: *const ACCESS_ALLOWED_ACE = entry.cast();
            let head = (*entry).Header;
            let counts = u32::from(head.AceType) == ACCESS_ALLOWED_ACE_TYPE
                && u32::from(head.AceFlags) & INHERIT_ONLY_ACE == 0
                && (*entry).Mask & rights != 0;
            if counts && !is_known(&text_of((&raw const (*entry).SidStart).cast_mut().cast())?) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        SERVER,
        access::tests::{join, list_of},
        is_administrator, keep_for, let_in, service_sid,
    };

    fn same(a: &Path, b: &Path) -> bool {
        fs::canonicalize(a).unwrap() == fs::canonicalize(b).unwrap()
    }

    #[test]
    fn the_programs_from_before_belong_to_the_same_installation() {
        let get = |program: &str| home(Path::new(program)).map(Path::to_owned);
        let app = Some(PathBuf::from(r"C:\Program Files\OTCenter"));
        assert_eq!(get(r"C:\Program Files\OTCenter\otcenter.exe"), app);
        assert_eq!(get(r"C:\Program Files\OTCenter\Previous\otcenter.exe"), app);
        assert_eq!(get(r"C:\"), None);
    }

    #[test]
    fn a_held_folder_stays_where_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let (above, away) = (dir.path().join("above"), dir.path().join("away"));
        let folder = above.join("data");
        fs::create_dir_all(&folder).unwrap();
        let held = Held::open(&folder).unwrap();
        assert!(same(held.path(), &folder));
        assert!(!held.path().to_string_lossy().starts_with(r"\\?\"));
        assert!(fs::rename(&above, &away).is_err());
        assert!(fs::rename(&folder, &away).is_err());
        assert!(fs::remove_dir(&folder).is_err());
        // Working in it goes on.
        fs::write(folder.join("x"), "x").unwrap();
        drop(held);
        fs::rename(&above, &away).unwrap();
    }

    #[test]
    fn a_held_folder_says_where_it_really_is() {
        let dir = tempfile::tempdir().unwrap();
        let there = dir.path().join("there");
        fs::create_dir_all(there.join("data")).unwrap();
        let link = dir.path().join("link");
        join(&link, &there);
        let held = Held::open(&link.join("data")).unwrap();
        assert!(held.path().ends_with(r"there\data"), "{:?}", held.path());
        assert!(Held::open(&link).is_err(), "a link itself");
        let file = there.join("file");
        fs::write(&file, "x").unwrap();
        assert!(Held::open(&file).is_err());
        assert!(Held::open(&there.join("nothing")).is_err());

        let long = there.join("a".repeat(120)).join("b".repeat(120));
        fs::create_dir_all(&long).unwrap();
        assert!(Held::open(&long).unwrap().path().ends_with("b".repeat(120)));
        assert_eq!(usual(r"\\?\UNC\nas\x".into()), Path::new(r"\\nas\x"));
        let disk = r"\\?\Volume{1}\x";
        assert_eq!(usual(disk.into()), Path::new(disk));
    }

    #[test]
    fn a_folder_is_closed_before_its_contents_change() {
        if !is_administrator() {
            eprintln!("not tried: needs administrator rights");
            return;
        }
        let account = service_sid(SERVER);
        let is_closed = |folder: &Path| {
            let list = list_of(folder);
            list.contains("D:P") && list.matches("(A;").count() == 2 && list.contains(&account)
        };
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("old");
        fs::create_dir(&old).unwrap();
        let_in(&old, "S-1-1-0").unwrap();
        let file = old.join("master.key");
        fs::write(&file, "x").unwrap();
        let before = list_of(&file);
        make_for(&old, &account).unwrap();
        assert!(!is_closed(&old), "one that is there stays as it is");
        Held::open(&old).unwrap().close_for(&account).unwrap();
        assert!(is_closed(&old), "{}", list_of(&old));
        assert_eq!(list_of(&file), before);

        let new = dir.path().join("not there/new");
        make_for(&new, &account).unwrap();
        assert!(is_closed(&new), "{}", list_of(&new));
        assert_eq!(owner(&new).unwrap(), "S-1-5-32-544");
        assert!(!is_closed(new.parent().unwrap()));
        let _held = Held::open(&new).unwrap();
        keep_for(&new, &account).unwrap();
    }

    #[test]
    fn program_files_is_the_usual_place() {
        let dir = Path::new(r"C:\Program Files");
        assert!(is_below(Path::new(r"c:\program files\OTCenter\x.exe"), dir));
        assert!(!is_below(Path::new(r"C:\Program Files 2\x.exe"), dir));

        let files = known_folder(&FOLDERID_ProgramFiles).unwrap();
        let there = files.join("Common Files");
        assert!(same(&in_program_files(&there).unwrap(), &there));
        assert_eq!(in_program_files(&files.join("no such program.exe")), None);
        assert_eq!(in_program_files(&std::env::current_exe().unwrap()), None);
        // A link can lead somewhere else tomorrow, so the place behind it counts.
        let dir = tempfile::tempdir().unwrap();
        let link = dir.path().join("link");
        join(&link, &files);
        let real = in_program_files(&link.join("Common Files")).unwrap();
        assert!(!real.starts_with(dir.path()), "{}", real.display());
    }

    #[test]
    fn a_folder_that_others_can_move_is_found() {
        let usual = known_folder(&FOLDERID_ProgramFiles).unwrap();
        assert_eq!(movable_by_others(&usual.join("OTCenter")), None);
        let usual = PathBuf::from(std::env::var_os("ProgramData").unwrap());
        assert_eq!(movable_by_others(&usual.join(r"OTCenter\backups")), None);
        if !is_administrator() {
            eprintln!("the rest was not tried: needs administrator rights");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let above = dir.path().join("Fabrika");
        let data = above.join("not there yet/OTCenter");
        fs::create_dir(&above).unwrap();
        keep_for(&above, &service_sid(SERVER)).unwrap();
        assert_eq!(movable_by_others(&data), None);
        // Everybody who is signed in, as on the data disk of an ordinary Windows.
        let_in(&above, "S-1-5-11").unwrap();
        assert_eq!(movable_by_others(&data), Some(above.clone()));
        // Its own rights do not count: the installation takes them away.
        assert_eq!(movable_by_others(&above), None);

        // Like a data disk, whose folders everybody may rename, but not the disk itself. What
        // the installation makes on the way gets these rights, so it has to look afterwards.
        let disk = dir.path().join("disk");
        fs::create_dir(&disk).unwrap();
        keep_for(&disk, &service_sid(SERVER)).unwrap();
        let made = std::process::Command::new("icacls")
            .arg(&disk)
            .args(["/grant", "*S-1-5-11:(OI)(CI)(IO)M"])
            .output();
        assert!(made.unwrap().status.success());
        let data = disk.join("Fabrika/OTCenter");
        assert_eq!(movable_by_others(&data), None);
        make_for(&data, &service_sid(SERVER)).unwrap();
        assert_eq!(movable_by_others(&data), Some(disk.join("Fabrika")));
    }
}
