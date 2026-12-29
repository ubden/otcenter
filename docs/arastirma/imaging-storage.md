# İmaj yedeği ve yedek hedefleri

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

Four separate pipelines are needed:
1. Vendor-native panel and PLC backups, treated as opaque files.
2. Raw card images on the server, via a small privileged helper.
3. Industrial PC images. Clonezilla works offline and scriptable. UrBackup, AGPLv3+, covers online imaging. Veeam, Disk2vhd and the Siemens IPC imager are "bring your own" and cannot be bundled.
4. One deduplicated, encrypted repository copied to NAS, S3 or cloud.

For the repository, restic 0.20.0 as a bundled child process is the lowest-risk choice (BSD-2, JSON output, documented exit codes). rclone 1.76.1 (MIT) adds OneDrive, Google Drive, SMB and WebDAV. Kopia 0.23.1 is the alternative where built-in S3 Object Lock renewal matters. Borg has no native Windows build and rustic_core's API is unstable.

Key traps:
- Current Go tools need Windows 10/Server 2016 or later, and Clonezilla dropped 32-bit in 3.2.1, so XP/7 Embedded boxes need offline imaging.
- SIMATIC cards must never be Windows-formatted.
- Siemens panel backup restarts Runtime, and restore deletes licences.
- MinIO is archived.

NIST SP 1339 (June 2026) and 800-82r3 section 6.2.4.3 give a ready checklist for hashing, restore tests and change management. IEC 62443 clause text is paywalled. Rockwell, GOT and full Weintek image backup remain unconfirmed.

## Bulgular

### 1. restic is the best fit as the embedded repository engine when run as a bundled child process

Go, BSD-2-Clause, v0.20.0 (19 Nov 2026; includes a restore symlink-redirect security fix, so ship at least this version). --json emits JSON lines keyed by message_type: status, verbose_status, error, summary, exit_error. Exit codes: 0 ok, 1 failed, 2 Go runtime error, 3 some source data unreadable (partial), 10 repository missing, 11 lock failed, 12 wrong password, 130 cancelled. Unknown codes must be treated as failure. Detect a missing repository with `restic cat config` = 10. Prefer environment variables, password-file or password-command for secrets. Map code 3 to the product state 'partial'.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://restic.readthedocs.io/en/stable/075_scripting.html))
- Denetim: doğrulandı. The technical facts hold: documented exit codes (0, 1, 2, 3, 10, 11, 12, 130), JSON output, unknown codes to be treated as failure. Pin 0.20.0 (19 Nov 2026) or later: it fixes a restore that could write outside the target through a symlink (#22180) and an ownership fallback to root (#22178). 'Best fit' is a judgement, and the licence file was not opened.

### 2. restic saves files and streams, not disks: a raw device must be piped in

A device node such as /dev/sda is stored only as a node entry, without its contents. Use `--stdin-from-command -- <reader>` with --stdin-filename. If the reader exits non-zero, restic exits 1 and creates no snapshot, whereas plain --stdin can silently store a truncated image. On Windows, --use-fs-snapshot takes a VSS snapshot per volume (vss.timeout default 120 s, vss.provider selectable). Feed uncompressed raw images so deduplication works, and let repository format v2 (restic 0.14+) compress. Images that are already gzip/zstd compressed deduplicate poorly (inferred).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://restic.readthedocs.io/en/stable/040_backup.html))
- Denetim: doğrulandı. restic's manual: device files are stored only as nodes, and content must be supplied on stdin. Use --stdin-from-command, because a failing source command then gives exit code 1 and no snapshot; a plain pipe cannot detect a truncated image. The deduplication and compression advice is inference. Same source as the claim.

### 3. Append-only mode gives immutability without S3, but prune must run under separate credentials

rest-server (BSD-2-Clause) offers --append-only, --private-repos and --tls (minimum TLS 1.2 by default). Its default data path is a temp folder, so always set --path. `rclone serve restic --append-only --private-repos` puts the same protocol in front of any rclone remote. forget/prune need delete rights and lock the repository so backups cannot finish. The restic docs recommend --keep-within* policies for append-only repositories, because an attacker can add fake snapshots that push real ones out of --keep-N rules.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://restic.readthedocs.io/en/stable/060_forget.html))
- Denetim: ayrıca doğrulanmadı

### 4. Kopia has built-in Object Lock support including lock renewal

Go, Apache-2.0, v0.23.1 (16 Jun 2026; fixes a rare race that could lose data, so older builds should not be shipped). Create with `--retention-mode COMPLIANCE --retention-period 30d`; renewal is off until `kopia maintenance set --extend-object-locks true`, and the full-maintenance interval must be at least 1 day shorter than the retention period. Azure needs version-level immutability; GCS needs versioning plus object retention; Backblaze must use the S3 engine. Object Lock normally has to be enabled at bucket creation. Google Drive (native, CLI only) and rclone backends are labelled experimental. `kopia snapshot verify --verify-files-percent=N` does sampled bit-rot checks. The docs suggest 1% daily, or 100% monthly.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://kopia.io/docs/advanced/ransomware-protection/))
- Denetim: ayrıca doğrulanmadı

### 5. rustic_core (Rust library) reads and writes restic's format but is not yet a safe sole engine

rustic_core 0.15.0 (27 Dec 2026), Apache-2.0 OR MIT; its README says it is at an early stage with an API subject to change, MSRV Rust 1.95. The rustic CLI v0.12.0 (17 Nov 2026) fixed a possible data-loss bug with parallel prune and backup. Because the on-disk format is restic's, a later switch from bundled restic to in-process rustic_core stays possible without migrating data. Whether to embed it now depends on the product's language.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/rustic-rs/rustic_core))
- Denetim: ayrıca doğrulanmadı

### 6. Borg should be ruled out for a Windows-first installer

Borg 1.4.5 documentation lists binaries for x86-64 Linux, FreeBSD and macOS only. WSL and Cygwin are described as experimental and little tested. It needs Python 3.10+ to build. It could at most be offered as an optional Linux target; ReaR lists BORG as a supported backup method.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://borgbackup.readthedocs.io/en/stable/installation.html))
- Denetim: ayrıca doğrulanmadı

### 7. rclone is the widest connector layer for NAS and consumer/enterprise cloud, and can be bundled or embedded

Go, MIT, v1.76.1 (9 Dec 2026). The librclone C ABI exposes RcloneInitialize, RcloneRPC(method, JSON), RcloneFreeString and RcloneFinalize; bindings exist for Python ctypes, Rust and others. The interface is marked experimental; on Windows load it as a DLL and never FreeLibrary it (this crashes the app). If using the rc HTTP API instead: endpoints require authentication since v1.74.0, and v1.76.1 also refuses unauthenticated loopback calls unless Host is an IP, localhost or *.localhost, so set credentials explicitly. OneDrive for Business/SharePoint requires v1.76+ before 1 April 2027 because Microsoft is retiring a download auth method. rclone now warns against its shared Google Drive client_id, so the installer needs a 'bring your own OAuth client' step.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://rclone.org/changelog/))
- Denetim: doğrulandı. Changelog: v1.76.1 (9 Dec 2026), remote-control authentication on by default since v1.74.0, host check in v1.76.1, OneDrive/SharePoint change due 1 April 2027, warnings about the shared client ID. The librclone README calls the library experimental and says it must never be unloaded, so a child process is safer. The Rust librclone crate dates from Feb 2025. 'Widest' and the licence were not checked.

### 8. Apache OpenDAL is a good in-process storage library, but it is not a backup repository

Rust core, Apache-2.0, v0.60.0 (8 Dec 2026), still 0.x with breaking changes per release. Services include fs, s3, sftp, webdav, onedrive and gdrive; bindings include Node.js, Python, Go and Java. SMB is not in its service tables, so mount the share or use a UNC path through fs. The SFTP page declares no Windows position. It gives no dedup, encryption, snapshots or retention, so use it only for simple file copies.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/apache/opendal))
- Denetim: ayrıca doğrulanmadı

### 9. A repository directly on SMB from a Linux host is risky; other transports are safer

restic documentation advises against a repository on a CIFS mount on Linux because of older-kernel problems, with GODEBUG=asyncpreemptoff=1 as the workaround. Better order for a NAS: rest-server or S3 on the NAS, then SFTP, then rclone's own SMB backend, then a mounted share. A Windows service cannot see a user's mapped drive letters, so store a UNC path plus credentials (inferred).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://restic.readthedocs.io/en/stable/030_preparing_a_new_repo.html))
- Denetim: doğrulandı. restic's manual advises against CIFS/SMB mounts on Linux because of kernel-related errors, with a GODEBUG workaround (issue #2659). The warning is about Linux mounts; SMB from a Windows host is a different case and still needs testing. The ranking of other transports is a judgement. Same source as the claim.

### 10. S3 Object Lock semantics the product must model

Needs versioning. COMPLIANCE: no user, including the account root, can delete or shorten. GOVERNANCE: bypass with s3:BypassGovernanceRetention plus header x-amz-bypass-governance-retention:true. A legal hold has no expiry. A delete without a version ID still returns 200 and only adds a delete marker, so 'object missing' does not mean the data is gone. A retention date can be extended, never shortened, in COMPLIANCE. In the UI, start customers in GOVERNANCE and require explicit confirmation for COMPLIANCE.

- Kanıt: üretici belgesi ([kaynak](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock.html))
- Denetim: ayrıca doğrulanmadı

### 11. Do not recommend or bundle MinIO; SeaweedFS supports Object Lock, Garage does not

The MinIO community repository was archived on 25 Apr 2026 and marked no longer maintained; source only, old binaries get no updates, AGPLv3. SeaweedFS (latest 4.59, 21 Dec 2026) documents GOVERNANCE, COMPLIANCE and legal hold; Object Lock must be enabled at bucket creation (https://github.com/seaweedfs/seaweedfs/wiki/S3-Object-Lock-and-Retention). Garage lists all six object-lock calls and versioning as missing (https://garagehq.deuxfleurs.fr/documentation/reference-manual/s3-compatibility/).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/minio/minio))
- Denetim: ayrıca doğrulanmadı

### 12. NAS-side WORM works with ordinary file copies but conflicts with a deduplicating repository

Synology WriteOnce (DSM 7.2, Btrfs shared folder): Compliance mode blocks folder deletion even by administrators; Enterprise mode lets authorised administrators delete the folder, volume or pool. Auto Lock locks a file after a set idle time; states are Immutable or Append-only (protected in 64 KB units). SMB and NFS clients can set locks. A restic or Kopia repository rewrites and deletes lock, index and pack files, so prune will fail inside a locked folder (inferred). Use WriteOnce for exported sealed bundles, or use NAS immutable snapshots around the repository.

- Kanıt: üretici belgesi ([kaynak](https://global.download.synology.com/download/Document/Software/WhitePaper/Os/DSM/7.2/enu/WriteOnce_White_Paper_enu.pdf))
- Denetim: ayrıca doğrulanmadı

### 13. Windows raw disk access rules for reading and writing SD/CF/CFast/USB cards

Open \\.\PhysicalDriveN with OPEN_EXISTING; administrator rights are required. Volumes open as \\.\X: without a trailing backslash and with FILE_SHARE_WRITE. Since Vista, a write to a disk handle succeeds only for sectors outside mounted volumes, or after FSCTL_LOCK_VOLUME or FSCTL_DISMOUNT_VOLUME on every affected volume. LOCK fails if any file is open or if it is a system/pagefile volume, which is a useful safety check in itself. A dismount without a lock can be remounted by any process. With FILE_FLAG_NO_BUFFERING, sizes and offsets must be sector multiples and buffers physical-sector aligned (VirtualAlloc). Add FILE_FLAG_WRITE_THROUGH for writes. Keep the volume handles open until write and verify finish, because closing them releases the lock.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-writefile))
- Denetim: doğrulandı. The CreateFileW page confirms administrator rights, OPEN_EXISTING, shared write for volumes, the no-trailing-backslash rule and the PhysicalDrive form. Excerpts of the WriteFile and FSCTL pages support lock and dismount before writing. ADD: reading the last sectors through a volume handle needs FSCTL_ALLOW_EXTENDED_DASD_IO, so image the physical drive. Always block the system disk in code.

### 14. An open implementation of 'which disk is safe' already exists: drivelist

npm drivelist 12.0.2 (balena, C++/Node, Apache-2.0), the module behind Etcher. It returns isSystem, isRemovable, isCard, isUSB and mount points. On Windows it uses IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS, IOCTL_STORAGE_GET_DEVICE_NUMBER, IOCTL_STORAGE_QUERY_PROPERTY and IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, checks known Windows folders, and also marks non-removable SCSI/IDE disks as system. It skips volumes with two or more extents. STORAGE_DEVICE_DESCRIPTOR adds vendor, product, serial, RemovableMedia and BusType. USB readers often report the reader's serial, not the card's, so never identify a card by that alone (inferred).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://cdn.jsdelivr.net/npm/drivelist@12.0.2/src/windows/list.cpp))
- Denetim: kritik, ayrıca doğrulanmadı

### 15. On Linux, opening the block device with O_EXCL is a kernel-enforced guard against a mounted disk

From Linux 2.6, O_EXCL without O_CREAT on a block device returns EBUSY when the device is in use, for example mounted. O_DIRECT needs alignment to the logical block size (BLKSSZGET, or statx STATX_DIOALIGN from 6.1). Suggested write path: open whole disk with O_EXCL|O_DIRECT, write, fsync, drop caches or reopen, then read back and hash.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://man7.org/linux/man-pages/man2/open.2.html))
- Denetim: ayrıca doğrulanmadı

### 16. SIMATIC memory card (S7-1500/ET 200SP) handling rules

Never format with Windows: the CPU cannot use the card until repaired. Format only in the CPU (STEP 7 online or CPU display). Do not delete __LOG__ or crdinfo.bin. File-level content: SIMATIC.S7S (program), S7_JOB.S7S (PROGRAM or FWUPDATE), FWUPDATE.S7S, SIMATIC.HMI\\Backup\\*.psb plus SIMATICHMI_Backups_DMS.bin (needed to use panel backups in STEP 7), Recipes, DataLogs, UserFiles, Backups. The manual allows copying content to a larger card with the CPU powered off, keeping retentive data; if configuration and retentive data differ, the CPU does a memory reset and goes to STOP. Blocks can be bound to the card serial number, so a cloned card will then not run: report 'bound to card', do not work around it. Pull the card with power off, or in STOP with no write access, and use Eject on Windows. Edition 11/2023.

- Kanıt: üretici belgesi ([kaynak](https://support.industry.siemens.com/cs/attachments/59193101/s71500_structure_and_use_of_the_PLC_memory_function_manual_en-US_en-US.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 17. Siemens Comfort and Unified Comfort panel backup: opaque file, same panel type, disruptive

Three routes: ProSave (Ethernet, PN/IO, MPI/PROFIBUS, S7Usb), SIMATIC Automation Tool (bulk over several panels) and the panel's own Backup/Restore to SD/USB. ProSave data types on Comfort: complete with licences, recipes, user administration; Unified offers only the complete backup with licences. The file cannot be opened in TIA Portal and restores only to the original or the same panel type. Restore erases flash and licence keys. Unified panels restart before and after a backup; after an Automation Tool backup Runtime restarts. So this needs a maintenance window. The Service Concept card must be a SIMATIC HMI SD card of at least 2 GB and must not be formatted. No ProSave command line was found in this document. V2.0, 09/2021.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/729/68373729/att_1081538/v2/68373729_BackupRestore_DOC_V20_en.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 18. ABB CP600 (PB610) has a documented full runtime and project backup, started at the panel

Runtime context menu > Backup: unloads the project, zips the whole QTHMI folder (runtime, projects, recipes, alarms, trends; plain or encrypted zip) to USB, SD or a network folder, then reloads. Data stored on USB/SD is not included. Not available in the Windows runtime or HMI Client. Restore through Update package or System Settings. On Linux-based units, https://<ip>/machine_config (port 443) > Management updates system parts with a pair of files, e.g. xxx-mainos-xxx.tar.gz and .md5. On WinCE units, System Mode has Upload Main OS / Configuration OS / Bootloader / FPGA to USB, from BSP V1.64 ARM or V2.73 MIPS. Manual revision 2.08, 2020; newer revisions not checked.

- Kanıt: üretici belgesi ([kaynak](https://www.ecdcontrols.com/resource/products/abb-pb610-panel-builder-600-manual-04-29-20-414.pdf))
- Denetim: ayrıca doğrulanmadı

### 19. Weintek: project upload is documented; a full OS image backup was not found

Utility Manager uploads over Ethernet or USB: the project arrives as .exob or .cxob and must be decompiled to .emtp or .cmtp before editing. It can also fetch event logs (.evt) and extended memory (.emi); history on external media is fetched by FTP. Data for SD/USB download is built in Utility Manager, except for cMT/cMT X, where EasyBuilder Pro builds it. On cMT X, EasyWeb 2.0 (https://HMI_IP/admin) has an [Upload Project] level that allows project upload/download and history backup. No documented command line was found. If decompile is disabled or protected, report 'protected'. Manual copy hosted by a distributor.

- Kanıt: üretici belgesi ([kaynak](https://www.rusavtomatika.com/upload_files/documents/weintek/EBPro/UserManual/eng/UserManual_separate_chapter/Chapter_02_Utility_Manager.pdf))
- Denetim: ayrıca doğrulanmadı

### 20. Schneider Harmony GTU system card is restored from a raw .bin image

BackupRecovery.exe on a PC writes a model-specific .bin to the System CFast (Type 1.0) or System SD card taken from the 'SYSTEM CARD' slot with power off. Images for HMIG3U and HMIG3X are attached to the article; HMIG5U, G5U2 and G5U22 images must be requested from support. The page does not describe creating a backup. This supports the raw-card approach for this family, with model-to-image matching as a mandatory check.

- Kanıt: üretici belgesi ([kaynak](https://www.se.com/ie/en/faqs/FA242275))
- Denetim: ayrıca doğrulanmadı

### 21. Clonezilla is the best offline, automatable bare-metal route for x64 industrial PCs

Clonezilla live 3.3.5-12 (Debian Sid snapshot 20 Dec 2026, kernel 7.3.9). Unattended by boot parameters: ocs_live_run, ocs_live_extra_param, ocs_live_batch=yes, ocs_prerun=dhcpcd, ocs_repository=nfs://, smb:// or dev:///LABEL=, ocs_daemonon=ssh. Save: `ocs-sr -z9p -gs savedisk NAME sda`. Restore: `ocs-sr -cs restoredisk NAME sda`; the target must be at least the source size unless -icds and -k1 are used. Use --batch rather than -b in boot parameters. Avoid SMB passwords in the boot line; -pfe is safer than -pe for encryption passphrases. partclone 0002 image format keeps only used blocks, with a CRC32 or XXH64 per 256 blocks. partclone is GPL-2.0, so run it as a separate program, not a linked library (licence reading inferred).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://clonezilla.org/clonezilla-live/doc/98_ocs_related_command_manpages/01-ocs-sr.doc))
- Denetim: kritik, ayrıca doğrulanmadı

### 22. Legacy boxes cannot run current agents: offline imaging is the only supported path

Go 1.21+ requires Windows 10/Server 2016 or later, and restic 0.20 builds with Go 1.26, so restic (and likewise current rclone and Kopia builds) will not run on XP, POSReady or 7 Embedded. Veeam Agent 13.2 starts at Windows 10 LTSC 2015/Server 2012 R2. Clonezilla dropped i686 images in 3.2.1 (March 2025, https://linuxiac.com/clonezilla-3-2-1-drops-i686-support-moves-to-linux-kernel-6-12/), so 32-bit-only CPUs need an archived older ISO kept offline, or the disk/CF moved to a reader. Windows CE panels: vendor backup or raw card only. Best product answer: 'pull the CF/SSD, image it on the server'.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://go.dev/doc/go1.21))
- Denetim: kritik, ayrıca doğrulanmadı

### 23. Write filters (EWF/FBWF/UWF) must be detected before imaging or restoring

UWF redirects writes to an overlay cleared at reboot and is managed with uwfmgr.exe, WMI or CSP; it replaced EWF/FBWF from Windows 7. Siemens' IPC imaging manual (V3.6, 05/2020) says to back up write-protected systems by starting the tool from its medium, and to disable the filter before restoring. That tool wraps Paragon Hard Disk Manager and is sold per IPC, so it cannot be bundled. Product rule: record filter type and state in the job metadata, and prefer an offline image on such units.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/windows/iot/iot-enterprise/customize/unified-write-filter))
- Denetim: ayrıca doğrulanmadı

### 24. UrBackup is the only open-source online imaging server found that matches AGPL-3.0 and Windows

C++, AGPLv3+. Server 2.5.39, Windows client 2.5.32, restore CD 2.6.0 x64. Windows images to VHD/VHDX/compressed VHDZ or raw copy-on-write; incremental by 512 KB chunk hashes. Features page also lists Linux images for ext and XFS on primary partitions, while the older manual says Windows only. Ports: 55414 web/HTTP API (/x), 55413 FastCGI, 55415 Internet clients, 35621-35623 client side. API wrapper python-urbackup offers start_full_image_backup, start_incr_image_backup and get_image_backups. Bare-metal restore by Debian-based CD/USB to a disk at least as large; different hardware may blue-screen. Listed for Windows 10/11 and Server.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://www.urbackup.org/features.html))
- Denetim: ayrıca doğrulanmadı

### 25. Microsoft and Veeam tools: usable if the customer installs them, not shippable

Disk2vhd: CLI `disk2vhd * file.vhd`, VSS-based, Vista or later, no BitLocker volumes; Sysinternals licence FAQ forbids redistribution (https://learn.microsoft.com/en-us/sysinternals/license-faq). DISM FFU: whole-disk, sector-based, hash table checked on apply, Windows 10 1709+/WinPE; not for encrypted disks or while VSS is enabled, and the documented flow assumes a sysprepped PC. Veeam Agent 13.2 Free (1 Dec 2026): no licence key, one job, targets local disk, SMB share or Veeam repository; not direct object storage. Same exclusion for Rockwell AssetCentre-style commercial tools.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/deploy-windows-using-full-flash-update--ffu))
- Denetim: ayrıca doğrulanmadı

### 26. wimlib is the embeddable file-based imaging option for Windows volumes

C library plus wimlib-imagex, v1.14.5 (29 Jan 2026), Vista and later. Tools are GPLv3+; the library is GPLv3+ or LGPLv2.1+ (LGPL valid on Windows builds, which do not link ntfs-3g). `wimcapture C: file.wim --snapshot` takes a VSS snapshot itself, needs Administrator and a 64-bit binary on 64-bit Windows. LZX default; --solid LZMS needs about 640 MB RAM per thread at 64 MiB chunks, too heavy for small IPCs. A WIM holds one volume only: also save partition layout, EFI/system partition, and rebuild boot files with bcdboot on restore (inferred). On Linux it can apply to an NTFS block device through NTFS-3G.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://wimlib.net/man1/wimcapture.html))
- Denetim: ayrıca doğrulanmadı

### 27. ReaR is the Linux IPC equivalent for bare-metal recovery

Bash, GPL-3.0, 2.9 is the latest stable (GitHub title dated 31 Jan 2025; automated snapshot builds continue to Dec 2026). Builds a bootable rescue system (OUTPUT=USB or PXE shown) from the running machine, with backup methods including BORG. `rear recover` overwrites the system disk. Non-interactive mode -n is marked experimental, so do not promise unattended restores. For small ARM panels and gateways, stream the disk over SSH into restic --stdin-from-command instead, ideally with the filesystem frozen or mounted read-only (inferred).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/rear/rear))
- Denetim: ayrıca doğrulanmadı

### 28. NIST SP 1339 is a two-page OT backup checklist the product can implement line by line

NIST OT Backup Quick Start Guide, June 2026. Asks for: criticality-based frequency and retention; backups tied to change management approval; media labels with system, date, time; on-site plus off-site copies; integrity by hashing, encryption or write-once media; stored hashes checked before a restore begins; regular restore tests on non-production systems; offline-to-online logic comparison for OT devices; and keeping licence keys, vendor tools, cables, firmware and printed logic with the backup set.

- Kanıt: üretici belgesi ([kaynak](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.1339.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 29. NIST SP 800-82r3 requirements; Rev. 4 is a public draft

Rev. 3 (Sept 2023), section 6.2.4.3: keep a list of all backups including installation media, licence keys and configuration; verify reliability and integrity where possible; on-site copy reachable by staff; secondary copy the same incident cannot destroy; test restoration within contingency tests; include backups in change management; access control. CP-9 selected at all impact levels; CP-9(1) integrity testing and CP-9(8) cryptographic protection at Moderate/High; CP-9(2) sampled restore and CP-9(5) alternate site at High. If devices cannot be tested, hashes are an accepted compensating control. Rev. 4 initial public draft, Sept 2026, adds emphasis on immutable copies and validating integrity before restore, plus restart order.

- Kanıt: üretici belgesi ([kaynak](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-82r3.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 30. IEC 62443 backup requirements can be named, but exact wording and levels were not verified

Part 3-3: SR 7.3 control system backup, SR 7.4 recovery and reconstitution; part 4-2: CR 7.3 with RE(1) backup integrity verification, CR 7.4. Part 2-4 Annex A groups nine backup/restore requirements for service providers: backup description, restore steps, portable media, backup verification, restore verification, performing backups to the owner's schedule, robustness (no process disturbance during backup), logging, and disaster recovery plan. Source is an academic dataset, not the paid standard. Security-level mapping of the enhancements was not found, so do not print compliance claims in the product.

- Kanıt: topluluk ([kaynak](https://researchdata.tuwien.ac.at/records/sy9e8-1ma52/files/IEC%2062443%202-4.json?download=1))
- Denetim: ayrıca doğrulanmadı

## Öneriler

- Use restic (at least 0.20.0) as a bundled, pinned child process, and bundle rclone (at least 1.76) as its bridge to OneDrive, Google Drive, WebDAV and SMB. Keep an internal repository interface so rustic_core or Kopia can replace it later. Verify the checksum of each bundled binary at start-up.
- Keep two stores: git for text exports and small project files, and the backup repository for binaries (.psb, .cxob, .zap, disk images). Git should hold only a manifest pointing to the restic snapshot ID and SHA-256. Do not put images in git.
- Ship card imaging as a separate small elevated helper with a narrow interface (list, read, write, verify), not as part of the web service. This limits administrator rights to one process.
- Wrong-disk safeguards, all enforced in the helper: hide system, boot, pagefile and multi-extent disks; refuse non-removable or non-USB/SD disks unless an expert switch is set; use 'insert the card now' detection by comparing lists before and after; show vendor, model, size, volume labels and detected content (e.g. SIMATIC.S7S); require the user to type the size or a short code; re-check disk identity immediately before the first write; refuse if the image is larger than the target; take a backup of the target card first.
- After every write: flush, close, reopen unbuffered, read back the image length and compare SHA-256, then store the result. For cards, also record sector size and total sectors. Default raw format: plain .img streamed into the repository; for export, seekable zstd plus a JSON manifest.
- Treat SIMATIC cards as a special case: default to file-level copy that keeps __LOG__ and crdinfo.bin; offer raw image as an extra copy only; never offer format; restore only to genuine SIMATIC cards; warn about card-bound blocks and retentive data reset. If a card or project is protected or bound, just report it.
- For panels, run vendor tools through an adapter that detects ProSave, SIMATIC Automation Tool, EasyBuilder Pro or PB610 if installed. Otherwise use a guided manual step with a watched drop folder that hashes and files the result. Mark each method with flags: disrupts_runtime, needs_maintenance_window, licences_included, same_model_only.
- Industrial PC plan: phase 1 is a generated Clonezilla USB/PXE profile per device (unattended save to NAS, checksum on, restore profile ready). Phase 2 is an optional UrBackup server connector through its port 55414 API. Phase 3 is import and indexing of images made by Veeam, Disk2vhd or FFU that the customer runs themselves.
- Never auto-restore. Restore wizard order: check hash, check exact model and firmware, take a safety backup of the current device, show what will be lost (licences, retentive data, IP), require a second person's approval, run, then compare and record the result.
- Add restore drills as a first-class scheduled task with evidence: weekly repository check with a sampled data read (restic check --read-data-subset=n/t), monthly test extraction, and a yearly bench restore to a spare. Show 'last proven restore' on every device, separate from 'last backup'.
- Implement 3-2-1 as a visible per-device score: local repository, NAS copy, off-site copy, with one immutable or offline. Use restic copy with a destination created by init --copy-chunker-params, and separate credentials for prune.
- Use a NIST SP 1339 and SP 800-82r3 section 6.2.4.3 checklist as the report template. Mention IEC 62443 clause numbers only as references, not as certification.
- Escrow the repository password: force the onboarding wizard to print or export a recovery key, because losing it makes all backups unreadable.

## Açık sorular

- ProSave and SIMATIC Automation Tool automation: no official ProSave command line was found, and the SDK/licence terms for the current Automation Tool were not opened. This decides whether Siemens panel backup can be unattended.
- Does a sector-by-sector clone of an S7-1500 or S7-1200 SIMATIC card onto a second genuine card start correctly? No Siemens statement or reliable test was found; only third-party blogs that contradict each other. Offer it as experimental.
- Siemens CPUs with a password for confidential configuration data (firmware 2.9/TIA V17 and later): a Siemens manual excerpt in search results says that password is not included in device backups, but the page could not be opened. Confirm it, because a restored spare CPU would then need the password entered separately.
- Rockwell PanelView Plus image backup and restore: Rockwell pages returned HTTP 403, so firmware, port and file details are unverified.
- Mitsubishi GOT2000: the Data Copy function (GT Designer3 manual section 15.7) appeared only in search results. Which system files it copies and whether restore needs the identical model are unconfirmed.
- Weintek cMT X: is there any documented full system image backup beyond project and history? None was found.
- IEC 62443-3-3 SR 7.3 enhancement text and security levels need the purchased standard.
- Archived 32-bit Clonezilla images (before 3.2.1): decide whether to document a download link or ship one, given that they no longer get security fixes.
- UrBackup documentation conflicts on Linux image support (manual says Windows only, features page says ext and XFS). Test before promising it.
- Which language will the backend use? Rust or Go would allow in-process rustic_core, or restic code reuse; other languages favour child processes.
- Research limit: the Firecrawl search service had no credits left, so the work used the built-in web tools. Several Siemens and Rockwell support pages and some manuals over 10 MB could not be opened.
