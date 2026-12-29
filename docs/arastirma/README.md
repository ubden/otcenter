# Araştırma notları

Katalogdaki boşlukları doldurmak için yapılan araştırmanın çıktısı. Sürücü yazmadan önce ilgili maddenin kaynağını aç ve denetim satırına bak.

| Konu | Bulgu | Ayrıca denetlenen |
|---|---|---|
| [Siemens ve Rockwell erişimi](siemens-rockwell.md) | 29 | 6 |
| [Mitsubishi, Omron ve Delta erişimi](mitsubishi-omron-delta.md) | 34 | 6 |
| [Schneider, ABB, Weintek, FATEK, LS ve CODESYS erişimi](other-vendors.md) | 31 | 6 |
| [Panel ekranına uzaktan erişim (VNC)](hmi-remote-vnc.md) | 33 | 6 |
| [Pazar ve açık kaynak alternatifleri](market.md) | 25 | 6 |
| [Proje dosya biçimleri ve fark alma](formats-diff.md) | 25 | 5 |
| [İmaj yedeği ve yedek hedefleri](imaging-storage.md) | 30 | 5 |
| [Teknoloji ve kurulum](stack-installer.md) | 29 | 5 |

Denetlenmeyen kritik iddia sayısı: 117.

## Hiçbir araştırmanın kapsamadığı boşluklar

- Priority brands with no checked claim at all: Delta (DVP, AS, AH, DOP panels), Omron, Rockwell, FATEK, LS and ABB. For these the plan has no verified port, protocol, identity, backup or restore method, although the user asked for all of them in depth.
- First-generation S7-1200 and older S7-1500 firmware: which Web API methods exist per firmware, and what the backup route is when Plc.CreateBackup is missing.
- FX5 program backup: SLMP has no file commands and FTP reaches only the SD card. No route without GX Works3 has been shown, so the product may have to report 'manual file import only'.
- Current M340/M580 backup path: EcoStruxure Automation Device Maintenance as the successor to Unity Loader, whether it has a command line, and whether UlUmas works on secured M580 firmware.
- HMI project and image backup/restore for Weintek, Siemens Unified/Comfort/Basic, Delta DOP, Mitsubishi GOT, Omron NB/NS and Rockwell PanelView. Only the VNC side was researched.
- Industrial PC imaging beyond raw media: live Windows imaging with VSS, bootable restore, driver differences and UEFI/BIOS. Raw disk rules alone do not give a tested bare-metal restore.
- Change detection for hardware configuration, tags, technology objects and safety program; the two Siemens checksums do not cover them. Equivalent signals for the other brands are unknown or unproven.
- Restore safety: operator approval, wrong-device check (model, serial, station), operating-state check, power-loss behaviour, rollback and an audit trail. Plc.RestoreBackup erases the program early.
- No real-device evidence: UMAS, SLMP file commands, S7 block upload and S7CommPlus were checked only in code or manuals. A self-written simulator repeats our own assumptions, so these drivers should be labelled experimental until field-tested.
- Certificate trust for the Siemens Web API (self-signed certificates, pinning, renewal), plus limits on sessions and tickets that could lock out operators.
- VNC gateway security: credential storage, TLS to the browser, view-only default, per-user rights, session logging, and warnings for panels with known flaws (SSA-538778, CVE-2020-15786).
- Licence review: AGPL-3.0 combined with MPL-2.0 (noVNC), LGPL-3.0 (S7CommPlus parts), GPL-3.0 code and proprietary vendor DLLs or tools that cannot be redistributed. The restic and rclone licence files were not opened.
- Secrets and disaster recovery of the server itself: where device passwords and the backup encryption key live, who can recover them, and how to rebuild if the server is lost.
- Git versus backup repository: which files go to git, size limits for large binary projects, retention, and who is recorded as author when a change was made outside the product in the vendor tool.
- Running TIA Openness from a service: licence and installed version per TIA release, interactive session needs, the access confirmation dialog, and one worker per TIA version.
- Vendor tool integration for the other brands (GX Works, CX-Programmer/Sysmac Studio, ISPSoft/DIADesigner, Studio 5000): whether documented automation or file watching exists to capture uploads and downloads made outside the product.
- Windows installer details: code signing, service account, firewall rules, port 5900/USB access, offline installation, upgrade and rollback, and the later Linux package.
- Safe discovery policy for fragile devices: scan rate, allowed ports, opt-in per network segment, and connection limits (for example FX5 allows 8 connections in total and one FTP client).
- Regulatory and process scope: IEC 62443, EU Cyber Resilience Act duties for open-source products, and change control for safety systems.
- Trademark and design limits for self-drawn device pictures and brand names in the library.
- Direct comparison with competitors for the claim that nothing like this exists: only octoplant, Copia and SDA were examined; open-source projects and other commercial tools were not surveyed here.
