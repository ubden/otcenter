//! What the system knows about the disk below a folder.

use std::path::Path;

/// Free and total bytes.
#[cfg(windows)]
pub fn room(dir: &Path) -> Option<(u64, u64)> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let (path, mut free, mut total) = (wide(dir), 0, 0);
    // SAFETY: the path ends with a zero; the value that is not wanted may be null.
    let ok =
        unsafe { GetDiskFreeSpaceExW(path.as_ptr(), &mut free, &mut total, std::ptr::null_mut()) };
    (ok != 0).then_some((free, total))
}

#[cfg(unix)]
pub fn room(dir: &Path) -> Option<(u64, u64)> {
    let disk = rustix::fs::statvfs(dir).ok()?;
    // What is left without the part that is kept for the administrator.
    Some((disk.f_bavail * disk.f_frsize, disk.f_blocks * disk.f_frsize))
}

/// Whether both folders lie on one physical disk. `None` when nobody can tell, such as for a
/// NAS or for two partitions behind a RAID controller that hides its disks.
#[cfg(windows)]
pub fn same_disk(a: &Path, b: &Path) -> Option<bool> {
    // A share of this very computer shows the same volume as the folder behind it.
    if volume_number(a)
        .zip(volume_number(b))
        .is_some_and(|(a, b)| a == b)
    {
        return Some(true);
    }
    let (a, b) = (disks(a)?, disks(b)?);
    Some(a.iter().any(|d| b.contains(d)))
}

#[cfg(unix)]
pub fn same_disk(a: &Path, b: &Path) -> Option<bool> {
    use std::os::unix::fs::MetadataExt;

    let device = |p: &Path| std::fs::metadata(p).ok().map(|m| m.dev());
    // Two file systems may still share a disk.
    (device(a)? == device(b)?).then_some(true)
}

#[cfg(windows)]
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Opens a folder or a volume only to ask about it, which needs no rights.
#[cfg(windows)]
fn handle(path: impl AsRef<Path>) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;

    let mut options = std::fs::OpenOptions::new();
    options.access_mode(0);
    options.custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    options.open(path).ok()
}

#[cfg(windows)]
fn volume_number(dir: &Path) -> Option<u32> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };

    let folder = handle(dir)?;
    let mut about = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle is open and `about` is a valid destination.
    let ok = unsafe { GetFileInformationByHandle(folder.as_raw_handle(), &mut about) };
    (ok != 0 && about.dwVolumeSerialNumber != 0).then_some(about.dwVolumeSerialNumber)
}

/// Numbers of the disks that hold the volume of a folder.
#[cfg(windows)]
fn disks(dir: &Path) -> Option<Vec<u32>> {
    use std::{mem::size_of_val, os::windows::io::AsRawHandle, ptr::null};
    use windows_sys::Win32::{
        Storage::FileSystem::{
            GetVolumeNameForVolumeMountPointW, GetVolumePathNameW,
            IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
        },
        System::IO::DeviceIoControl,
    };

    let (path, mut mount, mut volume) = (wide(dir), [0u16; 1024], [0u16; 64]);
    // SAFETY: the texts end with a zero, the destinations are as long as stated.
    let named = unsafe {
        GetVolumePathNameW(path.as_ptr(), mount.as_mut_ptr(), mount.len() as u32) != 0
            && GetVolumeNameForVolumeMountPointW(
                mount.as_ptr(),
                volume.as_mut_ptr(),
                volume.len() as u32,
            ) != 0
    };
    let name = String::from_utf16_lossy(volume.split(|c| *c == 0).next()?);
    if !named {
        return None;
    }
    let volume = handle(name.trim_end_matches('\\'))?;
    // One number and then 24 bytes for each part of the volume, of which the first four are
    // the disk. More parts than fit are cut off, which is an error.
    let (mut answer, mut length) = ([0u64; 100], 0);
    // SAFETY: the handle is open; `answer` is aligned and as large as stated.
    let ok = unsafe {
        DeviceIoControl(
            volume.as_raw_handle(),
            IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
            null(),
            0,
            answer.as_mut_ptr().cast(),
            size_of_val(&answer) as u32,
            &mut length,
            std::ptr::null_mut(),
        )
    };
    let parts = answer[0] as u32 as usize;
    if ok == 0 || parts == 0 {
        return None;
    }
    Some((0..parts).map(|i| answer[1 + 3 * i] as u32).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_folders_of_one_disk_are_recognised() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        assert_eq!(same_disk(a.path(), b.path()), Some(true));
        #[cfg(windows)]
        assert!(disks(a.path()).is_some_and(|d| !d.is_empty()));
        let (free, total) = room(a.path()).unwrap();
        assert!(0 < free && free < total);
        assert_eq!(room(Path::new(r"Z:\no\such\disk")), None);
    }
}
