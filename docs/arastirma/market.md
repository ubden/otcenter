# Pazar ve açık kaynak alternatifleri

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

No product I found combines everything planned, but every individual feature already exists somewhere, so "nothing like it on the market" should not be claimed. Scheduled backup, version history, diff and change alerts are standard in octoplant, AssetCentre, Copia and SDA. OTbase advertises floor maps. Ewon and IXON offer browser VNC. NetBox plugins draw floor plans and DIN-rail devices. Acronis does PC images. OTserver is already an AGPL-3.0 self-hosted OT inventory. Two tiny repositories, backup-clp and zenvosoft's manager, already version PLC files locally.

The defensible gap is the combination: open source, locally installed, collecting from PLCs and HMIs itself, git history, tracked images with restore, in-app VNC and a plant layout. A second likely gap is Delta, FATEK, LS and Weintek: Copia and SDA do not list them, and octoplant's matrix is behind a login. backup-clp already versions Delta and Weintek project files, but does not read PLCs.

Absence from my sources is not proof of absence. Rockwell, PLCtalk, Industrial Defender and some AMDT and Langner pages refused automated reading, so AssetCentre facts and much octoplant detail come from a consultant's site (Joltek). User-complaint evidence is thin. Veeam, Claroty, Nozomi, Dragos, OTORIO, Tosibox and Secomea were not assessed in depth.

## Bulgular

### 1. octoplant (AMDT) is the broadest commercial backup and versioning product by claimed device count, but its device matrix, prices and edition differences are not public.

Vendor claims 180+ device types: PLC, SCADA, HMI, DCS, robot, CNC, drives. Scheduled unattended jobs, full version history, Smart Compare (server/current/last version, live vs backup), who/what/when/why log, failure and unreachable-device alerts. The page names no vendors or models and does not mention image backup or dashboards.

- Kanıt: üretici belgesi ([kaynak](https://octoplant.com/solutions/plc-scada-hmi-backup-version-control-recovery/))
- Denetim: kısmen doğru. Refuted on editions: octoplant's pricing page publicly describes Core (up to 50 devices, no add-ons), Plus (100+) and Premium (250+), licensed by device count and campus. Actual prices are not shown. The solutions page confirms 180+ device types; the pricing page says 160+ vendors. A full device matrix was not found publicly. 'Broadest' is a vendor count, not an independent comparison.

### 2. octoplant is licensed per campus by device count, with no published price.

Core up to 50 devices (no optional add-ons), Plus 100+, Premium 250+. Unlimited jobs and unlimited document storage in all editions; documents do not count as devices.

- Kanıt: üretici belgesi ([kaynak](https://octoplant.com/pricing/))
- Denetim: ayrıca doğrulanmadı

### 3. octoplant is mainly on-premises and uses an approved-version model with check-out/check-in, not git.

Per a consultant's analysis: server plus desktop clients plus agents on separated subnets; PostgreSQL 17 since release 105 (August 2025), which also added the first web UI (view components, download ZIP, start preconfigured jobs) and a REST export API. Agent ports and authentication are not publicly documented. Some device families need the vendor's engineering software on the agent machine. Remote access is reported as not part of the product (separate comparison page on the same site).

- Kanıt: topluluk ([kaynak](https://www.joltek.com/technologies/amdt/octoplant/architecture))
- Denetim: kısmen doğru. The page confirms server, client and agents, PostgreSQL 17, a web interface and check-in/check-out. 'Not git' is an inference: the page never mentions git. It is a third-party page; no vendor architecture document could be opened. A release newer than 105 exists (107 seen in search results).

### 4. octoplant does not create disk images itself; it stores and versions images made by a third-party imaging tool.

An 'Image Service Integration' connects tools such as Drive SnapShot and Acronis. Image size limits, storage and restore testing are not described. The page's HMI examples are FactoryTalk View ME, WinCC and WinCC flexible; it does not mention Weintek. The official matrix is behind the myAMDT login.

- Kanıt: topluluk ([kaynak](https://www.joltek.com/technologies/amdt/supported-devices/scada-hmi-network-and-pcs))
- Denetim: kısmen doğru. The Acronis part is contradicted. Search excerpts of the vendor knowledge base say the Image Service cannot be used with Acronis and that its licence includes the Drive Snapshot licences; jobs place snapshot.exe on the target and create .SNA and .HSH files. So imaging is a bundled third-party engine run by octoplant, with documented image creation and restore, not merely storage of external images. The vendor page itself did not load, so this rests on excerpts.

### 5. versiondog and MDT AutoSave are effectively end of life, which creates a migration window.

Reported phases: renewals only 2023-2024, full support ended end of 2024, critical fixes only in 2025, consulting only in 2026. The schedule comes from AMDT partners; AMDT's own public sites did not show it.

- Kanıt: topluluk ([kaynak](https://www.joltek.com/technologies/amdt/versiondog-and-autosave))
- Denetim: ayrıca doğrulanmadı

### 6. Copia separates git support, visual diff and device backup; many devices get only one or two of the three.

All three: TwinCAT 3, CODESYS 3.5, Sysmac Studio 1.26-1.64, Studio 5000 v21-38, RSLogix 5000 v16-20, RSLogix 500, Control Expert 14.1-16.4, STEP 7 5.6 SP2-5.7 SP3, TIA V14 SP1-V21, PanelView (with limits). Git and diff but no device backup: ABB Automation Builder 2.5, B&R, Lenze, Festo, Machine Expert. FTP/SFTP/SCP or script integrations (KUKA, Cognex, Keyence, Ignition, FT View SE, Stratix, Cisco IE) get text line diffs only; binaries are just flagged as changed.

- Kanıt: üretici belgesi ([kaynak](https://docs.copia.io/docs/overview/supported-vendors-and-device-types))
- Denetim: kısmen doğru. The three-way split is confirmed, but details need correcting against Copia's own page: TIA device backup covers only V15.1-V21 (V14 SP1 and V15 have version control and diff only), RSLogix 500 backup is v8-v12, CODESYS is SP11-SP21, and Unity Pro v13 and WAGO CODESYS 3.5 also have all three. PanelView Plus 7 Standard backup covers v8-v13. Script and FTP integrations have no graphical diff.

### 7. Copia's public vendor page does not list Mitsubishi, Delta, LS, FATEK or Weintek.

Listed: ABB, B&R, Beckhoff, Cisco, CODESYS, Cognex, FANUC, Festo, GE, Ignition, Keyence, KUKA, Lenze, Omron, Rockwell, Schneider, Siemens, WAGO, plus generic FTP/SFTP/SCP/script devices, which might cover some unlisted brands. TIA Portal and PanelView Plus 7 backup are marked partial.

- Kanıt: üretici belgesi ([kaynak](https://copia.io/solutions/vendor/))
- Denetim: doğrulandı. Page opened: 18 named vendors plus 'Other', with none of Mitsubishi, Delta, LS, FATEK or Weintek. It shows only what is advertised; a generic script or FTP integration could still store files from those brands. Good market gap, but not proof of impossibility.

### 8. Copia is cloud-first, and the status of its self-hosted option is contradictory between sources.

Copia's own comparison page (marketing) lists a self-hosted option and an outbound-only DeviceLink agent. Joltek says customer-managed and air-gapped options were announced in June 2026 without general-availability documentation by October 2026. Neither source gives a price.

- Kanıt: üretici belgesi ([kaynak](https://copia.io/octoplant/))
- Denetim: ayrıca doğrulanmadı

### 9. SDA (Software Defined Automation) publishes a detailed backup/restore matrix by engineering tool; it lists no Delta, Omron, FATEK, LS, ABB or Weintek entry.

Backup and project restore: Automation Studio, TwinCAT 3.1 (4024/4026), ctrlX, CODESYS 3.5, GX Works2/3, Studio 5000 v21-37, Control Expert 15.3/16.0, SIMATIC Manager 5.6/5.7, TIA V15.1-V21, WAGO, SEW MOVIRUN. File (FTP/SMB) backup without restore: KUKA WorkVisual, zenon, Studio 5000 v15-20.

- Kanıt: üretici belgesi ([kaynak](https://docs.eu1.sdaconsole.io/core-concepts-and-features/pipelines/pipeline-supported-vendors/))
- Denetim: doğrulandı. Page opened: no Omron, Delta, FATEK, LS, ABB or Weintek entry. TIA V14 is listed without backup, and MOVISUITE is file-only. As with claim 36, this shows what is advertised, not what is technically possible. Same source as the claim.

### 10. SDA relies on a cloud control plane through an on-site gateway; its 'interactive map' appears to be a world map of sites, not a plant layout.

The gateway runs on Windows or Linux (IPC, VM, container, Raspberry Pi), connects outbound only on 443 to AWS IoT Core, and needs elevated privileges for routes and firewall rules. Q2 2026 release notes describe setting a gateway's position on a 'World Map'; equating that with the pricing page's Interactive Map is my inference. Joltek reports a vendor claim of on-prem/air-gapped support; the SDA pages I opened do not document it. I found no VNC documentation.

- Kanıt: üretici belgesi ([kaynak](https://docs.eu1.sdaconsole.io/core-concepts-and-features/sda-gateway/))
- Denetim: kritik, ayrıca doğrulanmadı

### 11. SDA prices per device in two tiers without publishing amounts, and puts the map and frequent backups in the higher tier.

Foundational: automated backup, version control, one-click restore/deploy, fleet dashboard. Advanced: weekday backups, CVE monitoring, RBAC/MFA, vault, SSO, local client, Interactive Map. No device minimum. Q3 2026 release notes add deployment requests that show a diff and need approval inside a time window.

- Kanıt: üretici belgesi ([kaynak](https://www.softwaredefinedautomation.io/pricing/))
- Denetim: ayrıca doğrulanmadı

### 12. FactoryTalk AssetCentre 16.00 (November 2025) is Rockwell-centred, with limited and version-bound third-party support.

Secondary source, because Rockwell pages returned 403. Reported: TIA Portal 15.1-19 only, Control Expert 15.2-16, GX Works2/3; password-protected Schneider projects are backed up but not compared; licence-protected ACD files fail without a dongle on the agent; maximum 100 agents; base server includes 10 assets and 4 agent groups; FactoryTalk Design Studio projects not supported; no published price. This adds the limits missing from the catalogue's short AssetCentre entry.

- Kanıt: topluluk ([kaynak](https://www.joltek.com/blog/plc-version-control-in-practice))
- Denetim: ayrıca doğrulanmadı

### 13. SIMATIC Automation Tool V5.0 already gives Siemens-only backup and restore, and HMI backup works without a paid licence.

Manual 02/2023. Without a licence or after the 21-day trial: full backup, recipe and user-data backup and restore for HMI only; program and firmware update also available. Basic adds CPU backup/restore. Advanced adds scheduling, archives, bulk insert and up to 10 parallel operations (otherwise 5). File type is .s7pbkp; a CPU backup holds load memory, retentive data and IP parameters, and must go through a CPU interface, not a CM/CP. The device catalogue is an Excel file; newer firmware is limited to operations of the latest listed version.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/353/109817353/att_1131192/v1/SAT_UserGuide_V5_0_de-DE_de-DE.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 14. SINEC NMS covers configuration backup, restore and topology for network devices, not PLC program versioning.

Central configuration backup with restore after hardware replacement, automatic discovery, physical and logical topology views. The page gives no licence terms or version and points to a compatibility list. It is a reference for topology UX, not a direct competitor.

- Kanıt: üretici belgesi ([kaynak](https://www.siemens.com/en-us/products/sinec/sinec-nms/))
- Denetim: ayrıca doğrulanmadı

### 15. A plant layout view is not unique: OTbase advertises floor maps showing where each device is.

OTbase (Langner) also offers automatic inventory, configuration-change timelines, network topology including fieldbuses, and an ISA-95 hierarchy, without hardware sensors. Products: Snapshot, Cloud, Enterprise; no prices on the page. Program backup is not mentioned. A search excerpt of its help centre says a bitmap or SVG can be uploaded per location with hotspots; that article itself returned 403.

- Kanıt: üretici belgesi ([kaynak](https://otbase.com/))
- Denetim: kritik, ayrıca doğrulanmadı

### 16. Security and visibility platforms can keep controller code history without being backup products.

Tenable OT Security: controller snapshots create a new code revision when content differs, with comparison against the previous version or a chosen baseline, marked added/deleted/edited. The page does not state restore or export. Equivalent functions in Claroty, Nozomi, Dragos, OTORIO and Industrial Defender were not verified from their own documentation.

- Kanıt: üretici belgesi ([kaynak](https://docs.tenable.com/OT-security/4_7/Content/Inventory/CodeRevisions.htm))
- Denetim: ayrıca doğrulanmadı

### 17. Browser VNC to HMIs is already common in remote-access products, usually through a cloud and the vendor's own gateway.

Ewon M2Web: HTTP, VNC and RDP in a browser over HTTPS, free with Talk2m, requires an Ewon gateway. Talk2m Free allows 1 VPN connection, 5 mobile/M2Web connections and 3 GB per month; Pro allows 5 VPN connections and 20 GB. IXON offers one-touch VNC/HTTP, with a free Remote Access plan and Plus at 300 EUR per month. Neither product page mentions scheduled PLC program backup.

- Kanıt: üretici belgesi ([kaynak](https://cdn.hms-networks.com/m2web))
- Denetim: kritik, ayrıca doğrulanmadı

### 18. Image backup of Windows/Linux HMI and SCADA PCs is a mature commercial category; the Acronis OT page names no PLC support.

Acronis Cyber Protect for OT: Windows XP SP1 to Windows 11, Server 2003 SP1 to 2022, Linux kernels 2.6.9-5.19; full, incremental and differential images; operator-run One-Click Recovery; restore to dissimilar hardware; NAS, SAN and cloud targets; works air-gapped. No price is shown. A Copia-Acronis pairing is marked 'coming soon' and still uses two consoles.

- Kanıt: üretici belgesi ([kaynak](https://www.acronis.com/en/products/cyber-protect-ot))
- Denetim: kritik, ayrıca doğrulanmadı

### 19. OTserver is the closest open-source neighbour for inventory: AGPL-3.0, self-hosted and active, but its README describes no program backup, VNC or floor plan.

Next.js and MongoDB 8 (replica set) via Docker Compose, with a Rust scanner for Windows/Linux. Read-only discovery (S7, EtherNet/IP, OMRON FINS, PROFINET, OPC UA, SNMP and others), PRONETA and Nmap import, site hierarchy, immutable change history, offline CVE matching. 11 stars, 325 commits, last push 2026-12-26. Offers a commercial licence and enterprise add-ons.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/OTserverOtter/OTserver))
- Denetim: kritik, ayrıca doğrulanmadı

### 20. backup-clp already versions Delta and Weintek project files, so 'no tool covers Delta or Weintek' would be false at file level.

MIT, Python 3.11+ standard library only, 3 commits, 0 stars. Polls folders or SMB shares and can fetch from HMIs over FTP/HTTP; no direct PLC protocol reads are described. SHA-256 content store with SQLite, waits for files to be stable, text/ZIP/binary diff, web timeline, hash-checked restore to disk, optional git export. Names WEG, Weintek EasyBuilder, Delta ISPSoft/DOPSoft and Siemens projects.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/GustavoHenriqueRocha/backup-clp))
- Denetim: kritik, ayrıca doğrulanmadı

### 21. zenvosoft/plc-backup-and-version-manager is a second near neighbour, but it states no licence and never connects to controllers.

Go web app, no external dependencies, checked on Windows 2026-12-22 with hand-written test data. Block-level comparison for Rockwell L5X, PLCopen XML, SCL/AWL/ST and ZIP; ACD and TIA projects compared as whole files. Check-out, two-person release, rollback reason, timed restore tests, weekly hash checks, printable restore sheets. Files arrive by browser, drop folder or JSON API (10 MB limit).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/zenvosoft/plc-backup-and-version-manager))
- Denetim: kritik, ayrıca doğrulanmadı

### 22. Drawn devices and floor plans already exist in the NetBox ecosystem.

netbox-cabinet-view 0.7.3 (2026-07-02, Apache-2.0, beta, NetBox 4.5/4.6): DIN rails, subracks and mounting plates as SVG, 65 generic front panels including PLC/fieldbus I/O, drag-to-place, clickable status-coloured ports. It lists no HMI panels, and its art is de-branded. The separate netbox-floorplan-plugin places racks and devices on a canvas with a background image and SVG export. A NetBox Labs article dated 2026-01-09 says the community device library lacks PLC types.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://pypi.org/project/netbox-cabinet-view/))
- Denetim: kritik, ayrıca doğrulanmadı

### 23. Oxidized is a strong open-source architectural model for scheduled collection into git.

Ruby, Apache-2.0, 130+ network OS types. Pattern: node source, input, per-device model, output, hooks. The git backend commits only on change; REST API and web UI via oxidized-web. Release 1.0.0 (2026-12-18, read from a release mirror) handles device output as binary, raises explicit errors instead of returning error strings, renames the githubrepo hook to gitremote and deprecates gitcrypt. It targets network gear, not PLC programs.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/ytti/oxidized))
- Denetim: kritik, ayrıca doğrulanmadı

### 24. Vendor-specific open-source git helpers exist and could be called as optional adapters.

Rockwell ra-logix-designer-vcs-custom-tools (MIT, .NET 10): explodes and rebuilds L5X; ACD conversion needs Logix Designer and its SDK; source-protected content changes on every export, producing false diffs. TIA-NSVCI (github.com/Fainty29/TIA-NSVCI, MIT): TIA V20/V21 through Openness to git, with a CLI; needs local TIA, the Openness user group and, to export program blocks, STEP 7 Professional; HMI support is WinCC Advanced only.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/RockwellAutomation/ra-logix-designer-vcs-custom-tools))
- Denetim: ayrıca doğrulanmadı

### 25. Several commonly cited open-source OT projects are archived or solve a different problem.

GRASSMARLIN: passive topology mapping, archived 2023-04-14. OpenPLC_v3: end of life, archived 2026-04-04; its successor openplc-runtime is dual GPLv3/commercial, uses HTTPS 8443 and builds an S7comm plugin, so it may be useful for simulation. Malcolm (Apache-2.0): traffic analysis; device backup is not described. Netdisco (BSD-3-Clause): SNMP/CLI network inventory, with no config backup mentioned.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/thiagoralves/OpenPLC_v3))
- Denetim: ayrıca doğrulanmadı

## Öneriler

- Positioning: say 'we found no open-source, locally installed product that combines program backup with git history, image tracking and restore, in-app VNC, plant layout and a drawn device library'. Do not say no alternative exists, and do not present backup, diff, inventory, VNC or floor maps as new on their own.
- Treat Delta, FATEK, LS and Weintek as the most promising coverage difference, and check octoplant's matrix before making it a public claim.
- Publish an honest per-model capability matrix from day one, with separate columns for discover, read identity, back up project file, read program from device, block-level diff, restore, image and VNC. Copia and SDA publish comparable matrices; octoplant's is behind a login.
- Support two acquisition paths equally: direct device reads where a documented method exists, and watched folders or uploads for vendor project files. Reuse the ideas in backup-clp: content hashing, waiting for file stability, polling on SMB shares.
- Follow the Oxidized structure: source, transport, per-device model, output, hooks. Commit only on change, treat device output as binary, and raise explicit error types.
- Keep large images outside git in a content-addressed store and commit only a manifest with hash, size, tool, firmware and location. Integrate with imaging tools instead of writing a disk imager.
- Normalise volatile fields before diffing (export dates, drawing positions, encoded protected blocks) and label protected content 'protected', to avoid false change alerts.
- UX patterns to adopt: approved version versus running version as the main status; side-by-side diff by block; deployment request showing the diff with an approval window; restore sheet with required software version, firmware and licence; timed restore tests; flashing an LED or screen to identify a device; and a floor map with clickable devices.
- Make restore a guided and tested process. The backup file is only one part; software release, licence, firmware match, network access, safe machine state and a functional test also matter.
- Offer VNC through a local browser proxy with no cloud account, per-device permission, view-only default and session logging. The remote-access products reviewed depend on a vendor cloud and gateway hardware.
- Offer an importer or side-by-side mode for plants leaving versiondog and AutoSave, and import and export with NetBox and OTserver so inventory work is not repeated.
- Ship a single Windows installer without Docker or a separate database server. OTserver needs Docker Compose and a MongoDB replica set, so simple installation is a practical difference.
- Draw the device art independently. netbox-cabinet-view is Apache-2.0 and useful as a reference for port overlays and DIN-rail snapping, but it is generic and lists no HMI panels.

## Açık sorular

- Does octoplant support Delta, FATEK, LS Electric or Weintek? Its matrix is behind the myAMDT login and no public page I opened mentions them.
- Do regional Chinese, Taiwanese, Korean or Turkish products already combine these functions? I did not search in those languages, so the gap claim is limited to mostly English sources.
- What do octoplant, Copia, SDA, AssetCentre, OTbase and Acronis cost? I found no published prices on the pages I could open. Forum figures seen in search excerpts are old and were not verified.
- How strong are user complaints today? PLCtalk returned 403 and Reddit blocks the search tool. Search excerpts of mostly old PLCtalk threads mention AssetCentre being costly and hard to configure, and weak AutoSave documentation, but I could not open the threads.
- Are Copia self-hosted and SDA on-premises/air-gapped deployments generally available? Sources conflict.
- Can SDA's remote access carry VNC to an HMI, even though I found no documentation of it?
- Do the AssetCentre 16 limits hold? Rockwell's own pages returned 403, so they need checking against the original release notes.
- Does a SIMATIC Automation Tool CPU backup require STOP mode, and what changed in V5.0 SP3 (04/2025)? I read only selected chapters of the 02/2023 manual.
- Not verified: backup functions in Claroty, Nozomi, Dragos, OTORIO and Industrial Defender; Veeam's support for legacy HMI operating systems; Tosibox and Secomea browser VNC; and backup features in Schneider's EcoStruxure Automation Device Maintenance.
- Process note: Firecrawl had no credits, so all research used WebSearch, WebFetch and the public GitHub API. WebFetch summarises pages with a small model, so matrices and version numbers should be rechecked at the source before they are hard-coded. WebFetch also automatically saved two PDFs (the Siemens manual and a Secomea plan sheet) in the session's tool-results folder, not in the project.
