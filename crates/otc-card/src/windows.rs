//! Finding disks and opening them raw on Windows.
//!
//! After "CreateFileW", "WriteFile", "FSCTL_LOCK_VOLUME" and the IOCTL pages of Microsoft
//! Learn; see `docs/arastirma/imaging-storage.md`, sections 13 and 14.

use std::{
    alloc::{Layout, alloc_zeroed, dealloc},
    ffi::OsString,
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStringExt,
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    slice,
};

use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_SHARING_VIOLATION, ERROR_WRITE_PROTECT,
        GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
    },
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    Storage::FileSystem::{
        BusTypeFileBackedVirtual, BusTypeMmc, BusTypeSd, BusTypeUsb, BusTypeVirtual,
        FILE_FLAG_NO_BUFFERING, FILE_FLAG_WRITE_THROUGH, FILE_SHARE_READ, FILE_SHARE_WRITE,
        FindFirstVolumeW, FindNextVolumeW, FindVolumeClose, GetVolumeInformationW,
        GetVolumePathNamesForVolumeNameW,
    },
    System::{
        IO::DeviceIoControl,
        Ioctl::{
            DISK_EXTENT, DISK_GEOMETRY_EX, FSCTL_DISMOUNT_VOLUME, FSCTL_LOCK_VOLUME,
            IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_DISK_IS_WRITABLE, IOCTL_STORAGE_QUERY_PROPERTY,
            PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY,
            StorageDeviceProperty, VOLUME_DISK_EXTENTS,
        },
        SystemInformation::GetWindowsDirectoryW,
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
};

use crate::{
    Access, Bus, CardError, CardResult, Content, Disk, Holds, Raw, Volume, disk::recognise,
};

/// `CTL_CODE(IOCTL_VOLUME_BASE, 0, METHOD_BUFFERED, FILE_ANY_ACCESS)`
const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x0056_0000;
const MAX_DISKS: u32 = 64;
/// Fits every sector size in use.
const ALIGN: usize = 4096;
const BUFFER: usize = 4 << 20;

pub fn access() -> Access {
    let mut token = null_mut();
    // SAFETY: the handle of the own process needs no closing, `token` is written on success.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Access::Rights;
    }
    // SAFETY: just opened, and closed only by this value.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut elevation = TOKEN_ELEVATION::default();
    let mut length = 0;
    // SAFETY: the structure and its length belong together.
    let ok = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenElevation,
            (&raw mut elevation).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut length,
        )
    };
    match ok != 0 && elevation.TokenIsElevated != 0 {
        true => Access::Ready,
        false => Access::Rights,
    }
}

pub fn list() -> CardResult<Vec<Disk>> {
    let volumes = volumes()?;
    let mut disks = Vec::new();
    for number in 0..MAX_DISKS {
        let Ok(file) = query_only(&drive(number)) else {
            continue;
        };
        let mut disk = describe(number, &file);
        for v in volumes.iter().filter(|v| v.disks.contains(&number)) {
            disk.volumes.push(v.shown.clone());
            for holds in &v.holds {
                if !disk.holds.contains(holds) {
                    disk.holds.push(*holds);
                }
            }
            disk.content = disk.content.or(v.content);
        }
        disk.volumes.sort_by(|a, b| a.path.cmp(&b.path));
        disks.push(disk);
    }
    Ok(disks)
}

fn drive(number: u32) -> String {
    format!(r"\\.\PhysicalDrive{number}")
}

/// Opens a disk or volume without the right to read or write it.
fn query_only(path: &str) -> io::Result<File> {
    OpenOptions::new()
        .access_mode(0)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .open(path)
}

fn describe(number: u32, file: &File) -> Disk {
    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceProperty,
        QueryType: PropertyStandardQuery,
        AdditionalParameters: [0],
    };
    let mut answer = [0; 1024];
    let length = control(
        file,
        IOCTL_STORAGE_QUERY_PROPERTY,
        bytes_of(&query),
        &mut answer,
    );
    let answer = &answer[..length.unwrap_or(0)];
    let u32_at = |at: usize| {
        let bytes = answer.get(at..at + 4)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    };
    // The texts lie behind the structure; an offset of 0 means that there is none.
    let text = |field: usize| {
        let start = u32_at(field).filter(|at| *at != 0)? as usize;
        let bytes = answer.get(start..)?.split(|b| *b == 0).next()?;
        Some(String::from_utf8_lossy(bytes).trim().to_owned())
    };
    let name = [
        text(offset_of!(STORAGE_DEVICE_DESCRIPTOR, VendorIdOffset)),
        text(offset_of!(STORAGE_DEVICE_DESCRIPTOR, ProductIdOffset)),
    ];
    let bus = u32_at(offset_of!(STORAGE_DEVICE_DESCRIPTOR, BusType)).map(|b| b as i32);
    let removable = answer.get(offset_of!(STORAGE_DEVICE_DESCRIPTOR, RemovableMedia));

    let mut geometry = [0; size_of::<DISK_GEOMETRY_EX>() + 256];
    let known = control(file, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], &mut geometry).is_ok();
    let field = |at: usize, length: usize| {
        let mut value = [0; 8];
        value[..length].copy_from_slice(&geometry[at..at + length]);
        u64::from_le_bytes(value)
    };
    let sector_at = offset_of!(DISK_GEOMETRY_EX, Geometry)
        + offset_of!(
            windows_sys::Win32::System::Ioctl::DISK_GEOMETRY,
            BytesPerSector
        );
    Disk {
        number,
        name: name
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .into(),
        serial: text(offset_of!(STORAGE_DEVICE_DESCRIPTOR, SerialNumberOffset)).unwrap_or_default(),
        bus: match bus {
            Some(b) if b == BusTypeUsb => Bus::Usb,
            Some(b) if b == BusTypeSd => Bus::Sd,
            Some(b) if b == BusTypeMmc => Bus::Mmc,
            Some(b) if b == BusTypeFileBackedVirtual || b == BusTypeVirtual => Bus::Virtual,
            _ => Bus::Internal,
        },
        removable: removable.is_some_and(|b| *b != 0),
        size: if known {
            field(offset_of!(DISK_GEOMETRY_EX, DiskSize), 8)
        } else {
            0
        },
        sector: if known { field(sector_at, 4) as u32 } else { 0 },
        volumes: vec![],
        holds: vec![],
        content: None,
    }
}

struct Mounted {
    /// `\\?\Volume{…}` without a backslash at the end, for opening.
    device: String,
    disks: Vec<u32>,
    shown: Volume,
    holds: Vec<Holds>,
    content: Option<Content>,
}

fn volumes() -> CardResult<Vec<Mounted>> {
    let failed = CardError::io;
    let mut name = [0; 128];
    let mut found = Vec::new();
    // SAFETY: the buffer and its length belong together; the handle is closed below.
    let search = unsafe { FindFirstVolumeW(name.as_mut_ptr(), name.len() as u32) };
    if search == INVALID_HANDLE_VALUE {
        return Err(failed("listing the volumes")(io::Error::last_os_error()));
    }
    loop {
        if let Some(volume) = mounted(&text(&name)) {
            found.push(volume);
        }
        // SAFETY: as above.
        if unsafe { FindNextVolumeW(search, name.as_mut_ptr(), name.len() as u32) } == 0 {
            break;
        }
    }
    // SAFETY: `search` is a valid search handle and is not used again.
    unsafe { FindVolumeClose(search) };
    Ok(found)
}

/// `None` for volumes that lie on no disk, such as an optical drive.
fn mounted(name: &str) -> Option<Mounted> {
    let device = name.trim_end_matches('\\').to_owned();
    let disks = extents(&query_only(&device).ok()?)?;
    let paths = paths_of(name);
    let mut holds = Vec::new();
    let has = |file: &str| std::fs::symlink_metadata(format!("{name}{file}")).is_ok();
    if on(&paths, windows_directory().as_deref()) || is_boot_volume(&has) {
        holds.push(Holds::Windows);
    }
    let own = [std::env::current_exe().ok(), std::env::current_dir().ok()];
    let data = std::env::var_os("ProgramData").map(PathBuf::from);
    if own.iter().chain([&data]).any(|p| on(&paths, p.as_deref())) {
        holds.push(Holds::Program);
    }
    if ["pagefile.sys", "swapfile.sys", "hiberfil.sys"]
        .iter()
        .any(|f| has(f))
    {
        holds.push(Holds::PageFile);
    }
    if disks.len() > 1 {
        holds.push(Holds::SpannedVolume);
    }
    let content = recognise(&has);
    let (label, file_system) = label_of(name);
    Some(Mounted {
        device,
        disks,
        shown: Volume {
            path: paths.first().cloned().unwrap_or_default(),
            label,
            file_system,
        },
        holds,
        content,
    })
}

/// The partition this computer starts from, which has no letter.
fn is_boot_volume(has: &dyn Fn(&str) -> bool) -> bool {
    has(r"EFI\Microsoft\Boot\bootmgfw.efi") || has("bootmgr")
}

fn on(paths: &[String], file: Option<&Path>) -> bool {
    let Some(file) = file.and_then(Path::to_str) else {
        return false;
    };
    // The path of a volume ends with a backslash, also when it is mounted in this very folder.
    let file = file.trim_start_matches(r"\\?\").trim_end_matches('\\');
    let file = format!(r"{}\", file.to_lowercase());
    paths.iter().any(|p| file.starts_with(&p.to_lowercase()))
}

fn windows_directory() -> Option<PathBuf> {
    let mut path = [0; 260];
    // SAFETY: the buffer and its length belong together.
    let length = unsafe { GetWindowsDirectoryW(path.as_mut_ptr(), path.len() as u32) };
    let path = path.get(..length as usize).filter(|p| !p.is_empty())?;
    Some(OsString::from_wide(path).into())
}

/// Numbers of the disks a volume lies on.
fn extents(volume: &File) -> Option<Vec<u32>> {
    let mut answer = [0; 1024];
    let length = control(
        volume,
        IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
        &[],
        &mut answer,
    )
    .ok()?;
    let answer = &answer[..length];
    let count = u32::from_le_bytes(answer.get(..4)?.try_into().ok()?);
    let start = offset_of!(VOLUME_DISK_EXTENTS, Extents);
    let mut disks = Vec::new();
    for n in 0..count as usize {
        let at = start + n * size_of::<DISK_EXTENT>() + offset_of!(DISK_EXTENT, DiskNumber);
        let number = u32::from_le_bytes(answer.get(at..at + 4)?.try_into().ok()?);
        if !disks.contains(&number) {
            disks.push(number);
        }
    }
    Some(disks)
}

fn paths_of(name: &str) -> Vec<String> {
    let mut paths = [0; 1024];
    let mut length = 0;
    // SAFETY: the name ends with a zero, the buffer and its length belong together.
    let ok = unsafe {
        GetVolumePathNamesForVolumeNameW(
            wide(name).as_ptr(),
            paths.as_mut_ptr(),
            paths.len() as u32,
            &mut length,
        )
    };
    let paths = if ok == 0 { &[][..] } else { &paths[..] };
    paths
        .split(|c| *c == 0)
        .take_while(|p| !p.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

fn label_of(name: &str) -> (String, String) {
    let (mut label, mut system) = ([0; 64], [0; 64]);
    // SAFETY: the name ends with a zero, buffers and lengths belong together, the values
    // that are not wanted may be null.
    unsafe {
        GetVolumeInformationW(
            wide(name).as_ptr(),
            label.as_mut_ptr(),
            label.len() as u32,
            null_mut(),
            null_mut(),
            null_mut(),
            system.as_mut_ptr(),
            system.len() as u32,
        )
    };
    (text(&label), text(&system))
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn text(wide: &[u16]) -> String {
    String::from_utf16_lossy(wide.split(|c| *c == 0).next().unwrap_or_default())
}

fn bytes_of<T>(value: &T) -> &[u8] {
    // SAFETY: only used for plain Windows structures, for as long as they are borrowed.
    unsafe { slice::from_raw_parts((value as *const T).cast(), size_of::<T>()) }
}

fn control(file: &File, code: u32, input: &[u8], output: &mut [u8]) -> io::Result<usize> {
    let mut length = 0;
    // SAFETY: the handle is open, buffers and lengths belong together, the call is not
    // overlapped.
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            code,
            if input.is_empty() {
                null()
            } else {
                input.as_ptr().cast()
            },
            input.len() as u32,
            if output.is_empty() {
                null_mut()
            } else {
                output.as_mut_ptr().cast()
            },
            output.len() as u32,
            &mut length,
            null_mut(),
        )
    };
    match ok {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(length as usize),
    }
}

/// Memory at an address that raw access accepts.
struct Buffer(*mut u8);

// SAFETY: the memory belongs to this value alone.
unsafe impl Send for Buffer {}

impl Buffer {
    const LAYOUT: Layout = match Layout::from_size_align(BUFFER, ALIGN) {
        Ok(layout) => layout,
        Err(_) => panic!("the alignment is a power of two"),
    };

    fn new() -> Self {
        // SAFETY: the layout is not empty.
        let memory = unsafe { alloc_zeroed(Self::LAYOUT) };
        assert!(!memory.is_null(), "no memory for the copy buffer");
        Self(memory)
    }

    fn all(&mut self) -> &mut [u8] {
        // SAFETY: `BUFFER` bytes were allocated and are borrowed through `self`.
        unsafe { slice::from_raw_parts_mut(self.0, BUFFER) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: allocated in `new` with the same layout.
        unsafe { dealloc(self.0, Self::LAYOUT) }
    }
}

struct RawDisk {
    file: File,
    size: u64,
    buffer: Buffer,
    /// Closing these would let Windows use the volumes again.
    _locked: Vec<File>,
}

/// Locks every volume of the disk and opens it past the file system. The caller has to
/// ask [`crate::refusal`] before.
pub fn open(disk: &Disk, write: bool) -> CardResult<Box<dyn Raw>> {
    let mut locked = Vec::new();
    for volume in volumes()? {
        if !volume.disks.contains(&disk.number) {
            continue;
        }
        let file = open_raw(&volume.device, write, 0)?;
        control(&file, FSCTL_LOCK_VOLUME, &[], &mut []).map_err(|_| CardError::InUse)?;
        if write {
            control(&file, FSCTL_DISMOUNT_VOLUME, &[], &mut [])
                .map_err(CardError::io("releasing the card"))?;
        }
        locked.push(file);
    }
    let flags = FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH;
    let file = open_raw(&drive(disk.number), write, flags)?;
    if write
        && let Err(e) = control(&file, IOCTL_DISK_IS_WRITABLE, &[], &mut [])
        && e.raw_os_error() == Some(ERROR_WRITE_PROTECT as i32)
    {
        // Better now than after an hour of saving. Any other answer means that the reader
        // does not know, and then the first write finds out.
        return Err(CardError::WriteProtected);
    }
    Ok(Box::new(RawDisk {
        file,
        size: disk.size,
        buffer: Buffer::new(),
        _locked: locked,
    }))
}

fn open_raw(path: &str, write: bool, flags: u32) -> CardResult<File> {
    let access = if write {
        GENERIC_READ | GENERIC_WRITE
    } else {
        GENERIC_READ
    };
    let opened = OpenOptions::new()
        .access_mode(access)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(flags)
        .open(path);
    opened.map_err(|e| match e.raw_os_error().map(|code| code as u32) {
        Some(ERROR_ACCESS_DENIED) => CardError::Rights,
        Some(ERROR_SHARING_VIOLATION) => CardError::InUse,
        Some(ERROR_FILE_NOT_FOUND) => CardError::Changed,
        Some(ERROR_WRITE_PROTECT) => CardError::WriteProtected,
        _ => CardError::io("opening the card")(e),
    })
}

impl Raw for RawDisk {
    fn size(&self) -> u64 {
        self.size
    }

    fn read_at(&mut self, at: u64, data: &mut [u8]) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(at))?;
        for part in data.chunks_mut(BUFFER) {
            let buffer = &mut self.buffer.all()[..part.len()];
            self.file.read_exact(buffer)?;
            part.copy_from_slice(buffer);
        }
        Ok(())
    }

    fn write_at(&mut self, at: u64, data: &[u8]) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(at))?;
        for part in data.chunks(BUFFER) {
            let buffer = &mut self.buffer.all()[..part.len()];
            buffer.copy_from_slice(part);
            self.file.write_all(buffer)?;
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.sync_all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_lies_on_the_volume_that_is_mounted_there() {
        let paths = [r"E:\".to_owned(), r"C:\Mount\Yedek\".to_owned()];
        for ours in [
            r"e:\data",
            r"\\?\E:\",
            r"c:\mount\yedek",
            r"C:\Mount\Yedek\x",
        ] {
            assert!(on(&paths, Some(Path::new(ours))), "{ours}");
        }
        for other in [r"C:\", r"C:\Mount", r"C:\Mount\Yedek 2", r"F:\"] {
            assert!(!on(&paths, Some(Path::new(other))), "{other}");
        }
        assert!(!on(&paths, None));
    }
}
