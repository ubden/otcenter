# Siemens ve Rockwell erişimi

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

Backup is the dividing line. Without a vendor IDE, only two families give a documented restorable program: S7-1500 (Web API backup, FW V3.0+) and most S7-1200 G2 (V4.1+), plus S7-300/400 as compiled blocks over classic S7. PanelView Plus gives up its .MER through open-source pymeu. Logix, SLC/MicroLogix and, by all evidence found, Micro800 need Rockwell software for editable source.

Identity and state are easy everywhere on Ethernet: SZL reads for S7-300/400, JSON-RPC for newer Siemens, CIP Identity plus status word for Rockwell.

Cheap change detection exists. S7-1500 and G2 from V4.2 return a program checksum over the Web API. TIA Openness offers station fingerprints, but not on S7-300. Logix has class 0xAC attributes, plus AuditValue if the program exposes it in a tag.

Vendor automation cannot be bundled. Use separate worker processes on a licensed engineering PC: .NET Framework 4.8 for Openness V21, .NET 10 for Logix Designer SDK. TIA jobs may need an unlocked desktop.

Gaps: Rockwell's sites blocked direct fetching, so several Rockwell items rest on mirrors or search excerpts and are labelled. The LOGO! and S7-200 SMART manuals were too large to open. Firecrawl credits ran out early.

## Bulgular

### 1. S7-1500 and S7-1200 G2 expose identity, mode, diagnostics and backup through an official JSON-RPC 2.0 Web API; this should be the primary Siemens driver.

POST https://[ip]/api/jsonrpc, token from Api.Login. Request body limit 64 KB up to FW V3.0, 128 KB from V3.1. Minimum FW, S7-1500 standard/T/F | S7-1200 G2: Plc.ReadOperatingMode 2.9 | 1.0; Plc.ReadModeSelectorState 3.1 | 1.0; DiagnosticBuffer.Browse and Alarms.Browse 3.1 | 1.0; Modules.DownloadServiceData 3.1 | 1.0; Files.Browse/Download 3.0 | 1.0; Plc.ReadCpuType, ReadStationName, ReadModuleName 4.0 | 4.1; Modules.Browse, ReadIdentificationMaintenance, ReadStatus, ReadLeds and Project.ReadInformation 4.1 | 4.1; Modules.UpdateFirmware 4.2 | 4.2. R/H CPUs mostly need 4.0 to 4.2. Read methods need the 'read_diagnostics' right (files need 'read_file'), so a least-privilege user is possible. The web server and that user must be configured in the TIA project. Source: manual edition 11/2026.

- Kanıt: üretici belgesi ([kaynak](https://support.industry.siemens.com/cs/attachments/109977246/s71500_webserver_function_manual_en-US_en-US.pdf))
- Denetim: doğrulandı. Read in the Siemens manual 11/2026 (A5E53797648-AC, pp. 132-137) and cross-checked with the compatibility table in Siemens' own .NET repository. Endpoint, 64 KB (up to V3.0) and 128 KB (from V3.1) request limits and the listed firmware minimums match. Session timeout is 120 s. LIMIT: it cannot be the only Siemens driver. The web server must be enabled in the TIA project, S7-300/400 and LOGO! are outside this manual, older S7-1500 firmware has fewer methods, and method coverage for first-generation S7-1200 was not established.

### 2. Plc.CreateBackup gives a full restorable S7-1500/G2 backup without TIA Portal. FW V4.2 also accepts it in RUN; earlier firmware requires STOP.

Needs right 'backup_plc'. Available from FW V3.0 on S7-1500 standard/T/F, V4.2 on R/H, V4.1 on S7-1200 G2. Not on Software Controller or S7-1500V; a footnote also excludes first-generation 1216/1217 CPUs. Flow: Api.Login, Plc.CreateBackup returns a ticket, download from the ticket endpoint, poll Api.BrowseTickets, Api.CloseTicket. Error 1004 'PLC not in STOP' applies up to V4.1. From V4.2 error 1006 allows STOP, RUN or RUN-Solo, not RUN-Redundant. A ticket created in STOP blocks return to RUN until it is finished. The default file name carries UTC time, module name, project name and F-collective signature. The file is a restore image, not editable source.

- Kanıt: üretici belgesi ([kaynak](https://support.industry.siemens.com/cs/attachments/109977246/s71500_webserver_function_manual_en-US_en-US.pdf))
- Denetim: doğrulandı. Manual pp. 104, 135, 281-282: backup right required; from V3.0 (standard/T/F), V4.1 (G2), V4.2 (R/H); not on S7-1500V or Software Controller. Error 1004 (not in STOP) applies up to V4.1; V4.2 also works in RUN. TRAPS: an open backup ticket created in STOP blocks return to RUN, so always close it, and backup is not possible in RUN-Redundant. The result is a CPU backup, not an editable TIA project. The Siemens repository is a pointer to the client; the detail comes from the manual.

### 3. Plc.RestoreBackup is a destructive multi-stage job and needs its own guarded state machine.

Needs right 'restore_plc', CPU in STOP, and the user's password sent again. F-CPUs also need the F-Admin right. Must run over a CPU interface by IPv4, not a CM/CP, IPv6 or the R/H system IP. Sequence: ticket, upload start, header check, restart after about 3 s, load memory is formatted, web server runs in reduced mode, second login (local mode only), second ticket and full upload, restart. The existing configuration is lost during the process. States to handle: waiting, ongoing, rebooting_format, rebooting, failed_invalid, failed_failsafe, failed_wrong_interface, failed. Siemens suggests polling about once per second and using Api.Ping after restarts.

- Kanıt: üretici belgesi ([kaynak](https://support.industry.siemens.com/cs/attachments/109977246/s71500_webserver_function_manual_en-US_en-US.pdf))
- Denetim: doğrulandı. Manual pp. 283-286: password sent again, F-Admin right for fail-safe CPUs, only through the CPU's own IPv4 interface, header check then restart after about 3 s, memory format, reduced mode with a new local login, second ticket and upload, polling about once a second. ADD: error 5 when load memory is write-protected and 1005 on failed authentication. The user program is erased early, so an interrupted restore leaves the CPU without a program; a TIA download is the documented way back. Same source as the claim.

### 4. From FW V4.2, S7-1500 and S7-1200 G2 return an online program checksum that matches the one TIA Portal displays, which makes an ideal cheap 'program changed' poll.

Project.ReadInformation (method from V4.1; the checksums object from V4.2) returns project_name, TIA and STEP 7 Safety versions, plc_program_standard_blocks (64-bit, all downloaded blocks except F-blocks) and text_lists (64-bit). Both values are shown in the CPU properties in TIA Portal. For F-CPUs also read Failsafe.ReadParameters (S7-1500 V3.1, G2 V1.0). Hardware-configuration-only changes are not described as covered by these two checksums.

- Kanıt: üretici belgesi ([kaynak](https://support.industry.siemens.com/cs/attachments/109977246/s71500_webserver_function_manual_en-US_en-US.pdf))
- Denetim: doğrulandı. Manual pp. 313-314: two 64-bit values (program and text lists) from V4.2 that match TIA Portal's CPU properties. IMPORTANT: safety blocks are excluded, and hardware configuration, tags and technology settings are not described as covered. Read the fail-safe signature separately (Failsafe.ReadParameters, V3.1 or G2 V1.0) and still run periodic full backups. Same source as the claim.

### 5. Siemens publishes an MIT-licensed .NET client for this Web API that already handles tickets and backup/restore.

Package Siemens.Simatic.S7.Webserver.API; targets .NET Framework 4.8, .NET Standard 2.0, .NET 10 and 11. ApiBackupHandler covers backup and restore. Compatibility table: S7-1500 and R/H FW 2.9 to 4.2; S7-1200 G2 FW 1.0, 4.1, 4.2; first-generation S7-1200 FW 4.5, 4.6, 4.7 with client versions 1.0 to 2.2. Newest release seen is v3.3.115, dated 21 Dec with no year shown on the page. The table does not say which methods a first-generation S7-1200 offers; query Api.Browse at runtime and enable features from the answer.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/siemens/simatic-s7-webserver-api))
- Denetim: doğrulandı. NuGet: 3.3.115, updated 21 Dec 2026, MIT. Firmware V4.2 needs client 3.3.110 or later. The Siemens manual also points to an official Python client. In a Rust product it is best used as a reference for ticket handling, since bundling it adds the .NET runtime.

### 6. python-snap7 is now a pure-Python MIT library covering classic S7 for S7-300/400 and LOGO! 8, with limited use on newer CPUs.

Version 3.9.1, 26 Dec 2026, Python 3.11+, no native DLL. Support matrix: S7-300/400 full; LOGO! 8 full through the Logo class; S7-200 SMART partial (basic Ethernet read/write); S7-200 serial PPI experimental; S7-1200/1500/ET 200SP only non-optimized DBs, I/O and markers with PUT/GET enabled; S7-1500R/H none. PUT/GET is unauthenticated and off by default, so do not ask customers to enable it. S7-1200/1500 generally refuse block upload: a 1212C on FW 4.7.3 answered class 0x81, code 0x04.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://python-snap7.readthedocs.io/en/latest/plc-support.html))
- Denetim: doğrulandı. PyPI: 3.9.1 (26 Dec 2026), MIT, Python 3.11+, no native library. The support table matches; an S7-1212C with FW 4.7.3 refused block operations. Its published hardware tests used 3.2.1, not the current release. In a Rust product it is a useful behavioural reference, not a dependency.

### 7. S7-300/400 programs can be pulled without STEP 7 as compiled blocks, and per-block information serves as a change fingerprint.

Classic S7 over ISO-on-TCP, TCP 102. Calls: list_blocks (count per type), list_blocks_of_type, get_block_info(type, number), full_upload(type, number), which returns the whole block including header and footer. Store one binary file per block plus a JSON manifest built from the block-info fields, and commit that to git. The result is MC7 code without symbols or comments, because S7-300/400 do not hold them. If get_protection or an upload error shows read protection, report 'protected' and stop. The exact field list of TS7BlockInfo was not visible in the page I read.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://python-snap7.readthedocs.io/en/latest/API/client.html))
- Denetim: kritik, ayrıca doğrulanmadı

### 8. Read-only SZL (SSL) IDs for S7-300/400 inventory and health are documented by Siemens.

xy11 module identification: index 1 = order number, index 6 and 7 = version records. xy1C component identification: index 1 station name, 2 module name, 3 plant identification. xy74 LED status; xy91 module status; xy92 and xy94 rack/station status; xy95 and xy96 PROFINET IO and DP status; xyA0 diagnostic buffer; 0232 index 4 protection data; xy32 communication status. python-snap7 uses 0x001C for CPU info, 0x0011 for order code, 0x0131 for CP info, 0x0232 index 4 for protection and 0x0424 for RUN/STOP. It reports STARTUP, HOLD and DEFECT as STOP, so pair it with the LEDs and diagnostic buffer. 0x0424 does not appear in the chapter list of the 05/2010 manual I read.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/604/44240604/att_67003/v1/s7sfc_en-EN.pdf))
- Denetim: ayrıca doğrulanmadı

### 9. Open S7CommPlus drivers can read S7-1200/1500 state and block content, but they are unofficial and best treated as an optional experimental plug-in.

DotNetProjects.S7CommPlusDriver 6.18.0 (NuGet, 26 Dec 2026, LGPL-3.0-or-later, .NET 6+ and Framework 4.8): GetCpuInfo, GetCpuState, cycle time, memory, BrowseBlocks, GetBlockContent (1 to 16 blocks per batch), symbol comments. Writes are off unless WriteEnabled. Certificates are accepted unchecked by default, so pin them. An engineering-role session can block a TIA hardware download; keep the HMI role. It is a fork of thomas-v2/S7CommPlusDriver, which calls itself not for production. Python alternative: s7commplus 0.11.0 (25 Dec 2026, MIT with some LGPL-derived data files). The format of returned block content and know-how handling are not documented. Restrict use to the TLS mode with configured credentials, not the legacy challenge mode.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://www.nuget.org/packages/DotNetProjects.S7CommPlusDriver/6.18.0))
- Denetim: ayrıca doğrulanmadı

### 10. TIA Openness station upload pulls hardware, software and files into an open project; it is the documented route to an editable copy.

myProject.GetService<StationUploadProvider>().StationUpload(address, delegate). Address = Configuration mode 'PN/IE', PC interface, IP. Options cannot be narrowed: always hardware, software and files. The delegate supplies the read password as a SecureString; an unanswered prompt throws and aborts, which the product should map to 'protected'. UploadMissingProducts can be TryUpload or NoAction. Limits: not into a device group; no S7-1200 V1 through CM/CP; NAT only with direct one-to-one mapping, no NAPT; no S7 routing combined with a NAT router. The page gives no list of supported CPU families.

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v20/tia-portal-openness-api-for-automation-of-engineering-workflows/tia-portal-openness-api/functions-for-accessing-the-data-of-a-plc-device/functions-for-downloading-data-to-plc-device/uploading-plc-device))
- Denetim: kritik, ayrıca doğrulanmadı

### 11. Openness can read station fingerprints for a quick online comparison before any upload; S7-300 is not supported.

tiaPortal.GetService<FingerprintDataProvider>().GetFingerprintData(address, delegate) returns identifier/value string pairs. A project must be open and the PLC offline in TIA; a read password may be requested. S7-300 throws EngineeringTargetInvocationException. Separately, PlcSoftware.GetService<PlcChecksumProvider>().Software gives the checksum of the compiled offline program (null if not compiled, service null if unsupported). For FW below V4.2 this pair is the best documented fingerprint, at the cost of a running TIA instance.

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v20/tia-portal-openness-api-for-automation-of-engineering-workflows/tia-portal-openness-api/functions-for-accessing-the-data-of-a-plc-device/functions-for-accessing-plc-service/accessing-fingerprint-for-quick-station-compare))
- Denetim: kritik, ayrıca doğrulanmadı

### 12. Openness V21 breaks compatibility with older clients, so the TIA adapter should be a separate process, probably one build per API generation.

V21 supports only .NET Framework 4.8. Siemens.Engineering.dll is split into modular assemblies, the public key token changed, and applications must be rebuilt; V21 builds do not run on earlier versions. From V21 the firewall allow-list is version-independent, so approval is needed once per application. V21.1 documentation is dated 12/2026. The Windows user must be in the 'Siemens TIA Openness' group, and TiaPortalMode.WithoutUserInterface exists (both read in the V16 manual).

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v21/readme-tia-portal-openness/major-changes-for-long-term-stability-in-tia-portal-openness-v21))
- Denetim: kritik, ayrıca doğrulanmadı

### 13. Since V18, Openness checks product licences explicitly, so automated TIA jobs need a licensed STEP 7/WinCC on the worker PC.

Before V18 the API ran without an explicit check. From V18 it throws an exception, in some APIs LicenseNotFoundException, when the product licence behind a used feature is missing. The page does not map functions to licences. Consequence: the open-source product cannot supply this function on its own; onboarding must detect installed TIA versions, group membership and licence errors and show them clearly.

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v20/tia-portal-openness-api-for-automation-of-engineering-workflows/major-changes/major-changes-for-long-term-stability-in-tia-portal-openness-v18?contentId=p9iG0YYmXgKBE5rIBBUorw))
- Denetim: kritik, ayrıca doğrulanmadı

### 14. SIMATIC SD is Siemens' text export made for version control and should be the git format for S7-1200/1500 blocks.

Each block becomes .s7dcl (code and interface) plus .s7res (multilingual comments, YAML). V21 covers LAD, FBD and SCL, for OB, FB, FC, DB and PLC data types. Export through PlcBlock.ExportAsDocuments(...) in Openness or through the Version Control Interface. Limits: know-how-protected and write-protected blocks are excluded; alarms/supervisions and SiVArc are not exported; AT is unsupported; OB type and the 'IEC Check' attribute are lost on re-import; LAD blocks from before V20 Update 4 must be regenerated. Use it for diff and history, and keep the .zapXX archive as the restore master.

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v21/creating-and-managing-blocks/exporting-and-importing-blocks-in-simatic-sd-format-s7-1200-s7-1500-s7-1200-g2/exporting-and-importing-blocks-in-simatic-sd-format-s7-1200-s7-1500-s7-1200-g2))
- Denetim: kritik, ayrıca doğrulanmadı

### 15. SIMATIC Automation Tool (SAT) V5.0 is the vendor route for bulk CPU and HMI backup outside TIA; its licence table shows full backup and restore of HMIs, but not CPUs, without a licence.

User guide V5.0, 02/2023. Backup files are *.s7pbkp. A CPU backup holds load memory and retentive data and must go through a CPU interface, not CM/CP. Editions: 21-day trial, Basic, Advanced. The no-licence column reads 'HMI only' for full backup, recipes, user data and restore. CPU backup therefore needs a paid edition (inferred: tick marks in the Basic and Advanced columns did not survive text extraction). Its scheduler needs Advanced. A web search result listed a separate 'SAT SDK V5.0' product; its terms and any newer version are unknown.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/353/109817353/att_1131192/v1/SAT_UserGuide_V5_0_de-DE_de-DE.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 16. Siemens panel backup is disruptive: the panel or its runtime restarts, so it must run in an approved window, never as a silent nightly job.

ProSave supports Comfort panels over MPI/PROFIBUS, Ethernet, PN/IO and S7USB with data types complete backup, recipes and user administration. For Unified panels only 'Complete backup with licenses' is offered, over Ethernet, and the panel restarts at the start and end. SAT restarts the runtime after a Unified backup. The backup cannot be opened in WinCC and restores only to the same panel type. No-downtime alternative for Comfort: the Service Concept continuously mirrors OS, project, licences and settings to a SIMATIC HMI memory card of at least 2 GB (6AV2181-8XP00-0AX0). I found no documented ProSave command line. Document edition 09/2021.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/729/68373729/att_1081538/v2/68373729_BackupRestore_DOC_V20_en.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 17. SNMP cannot be the default Siemens discovery path, while PROFINET DCP still answers but needs layer-2 access.

The S7-1500 agent is SNMPv1 on UDP 161, on by default below FW V3.0 and off by default from FW V3.0 and on S7-1200 G2 from V1.0. Default read community is 'public'; a V3.0+ CPU carrying an older project keeps SNMP on. DCP uses Ethertype 0x8892: enabled up to FW V3.0, enabled with write protection from V3.1, and it can be disabled per interface. DCP does not cross routers, so remote cells need a small collector. Source: communication manual, edition 11/2026.

- Kanıt: üretici belgesi ([kaynak](https://support.industry.siemens.com/cs/attachments/59192925/s71500_communication_function_manual_en-US_en-US.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 18. DCP discovery on Windows normally depends on Npcap, whose free licence forbids bundling and thus conflicts with a one-click installer.

The free edition covers five copies and does not allow redistribution inside other software without permission; use solely with Nmap, Wireshark or Defender for Identity is exempt. The authors suggest open-source projects ask users to install Npcap themselves. pnio-dcp (used by python-snap7's 'discovery' extra, returning name, IP, MAC, netmask, gateway and family) requires Npcap or WinPcap on Windows according to a search excerpt. Its licence was not verified.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/nmap/npcap/master/LICENSE))
- Denetim: kritik, ayrıca doğrulanmadı

### 19. Logix identity, mode, key position and fault state come from one unauthenticated CIP Identity read.

Discovery is EtherNet/IP ListIdentity on port 44818. Then Get_Attributes_All on Identity (class 0x01, instance 1) gives vendor, product type, product code, revision, status, serial and product name. pycomm3 decodes the two status bytes: first byte 0x60 with second 0x10/0x11 = RUN, 0x30/0x31 = REMOTE RUN; first byte 0x70 with second 0x20/0x21 = PROGRAM, 0x30/0x31 = REMOTE PROGRAM; the source cites Rockwell KB 28917. For Micro800 it drops the backplane segment from the path, skips the program-name read and sends one tag per request. The port number and general fault bits come from general CIP knowledge, not from this page.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/ottowayi/pycomm3/master/pycomm3/cip/status_info.py))
- Denetim: kritik, ayrıca doğrulanmadı

### 20. Logix has a documented change probe that needs no project edit: class 0xAC, attributes 1, 2, 3, 4 and 10.

Get_Attribute_List (0x03), path 20 AC 25 00 01 00, data 05 00 01 00 02 00 03 00 04 00 0A 00. Any difference means the symbol or template list may have changed. Status 0x05 means a download is in progress; 0x10 means the controller is password locked, so report 'protected'. May be grouped with tag reads in a Multi Service Packet, never with writes. The manual (1756-PM020D, June 2016, read on a mirror) ties it to tags and UDTs, so a logic-only edit may be missed. Forum testing reports undocumented attribute 8 as a program-edit timestamp, 3 and 4 as download times and 10 as ACD creation time (https://forum.inductiveautomation.com/t/logix-driver-detect-edits-in-the-plc/40601.md).

- Kanıt: üretici belgesi ([kaynak](https://silo.tips/download/logix5000-data-access))
- Denetim: kritik, ayrıca doğrulanmadı

### 21. AuditValue is Logix's real change-detection value, but only GSV access is documented in what I read, so the plant must copy it into a tag.

The controller AuditValue changes when an event selected in the 64-bit ChangesToDetect mask occurs. Not supported in versions 19 and earlier, and not populated on 1769-L3x and L4x. The controller log holds up to 100 entries (downloads, online edits, forces, mode changes, major faults, SD events) and can auto-save as tab-separated text to SD at 80% full; that is off by default. Total Entry Count and Execution Modification Count are also readable by GSV. Offer an importable rung that copies AuditValue and the counters to read-only tags. Read from a mirror of 1756-PM015I.

- Kanıt: üretici belgesi ([kaynak](https://www.readkong.com/page/logix-5000-controllers-information-and-status-1852484))
- Denetim: kritik, ayrıca doğrulanmadı

### 22. No open-source library uploads a Logix program; the automation route is the Logix Designer SDK, current version 3.00.00.

Clients: Python and C# from 2.02 (C++ only in 1.00, 1.01 and 2.01). Projects v31 or later only. FactoryTalk Linx only, no RSLinx. Server on TCP 53204; maximum project 500 MB; online tag access up to 65,000 bytes per call; .NET 10. Documented examples cover mode change, download, storing to SD and version conversion. Upload is not in the parts I read, but a commercial backup product uses the SDK for it. Rockwell blocked direct fetching: this comes from a text extract of the guide returned by a search tool. The version list was read at compatibility.rockwellautomation.com. That no open library uploads programs is my conclusion from the libraries reviewed.

- Kanıt: üretici belgesi ([kaynak](https://literature.rockwellautomation.com/idc/groups/literature/documents/gr/ldsdk-gr001_-en-p.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 23. Logix backup through the SDK can run as a Windows service, but it needs a licensed Studio 5000 and a real user account.

Field requirements published by a commercial backup vendor: Service or Professional edition with current support, every matching Logix Designer major version installed, the SDK chosen under 'Customize' during setup, service LDSDKService running and .NET 10 x86 runtime. FactoryTalk activation fails under Local System, so use a named user. RSLinx Classic (up to v37) cannot back up through a parent PLC and does not support several newer CPUs, including 5069-L320ERS2 and L330ERS2 types, 1756-L902TS/L905TS/L908TS and L83EP; use Linx for those.

- Kanıt: topluluk ([kaynak](https://docs.copia.io/docs/devicelink/basic/rockwell/rockwell-logix-designer))
- Denetim: kritik, ayrıca doğrulanmadı

### 24. Rockwell publishes MIT tools that turn L5X/ACD into git-friendly folders; adopt them rather than writing an L5X splitter.

rockwellautomation/ra-logix-designer-vcs-custom-tools, C#, .NET 10, repository updated 1 Sep 2026, no tagged releases. l5xplode explodes and implodes L5X into XML and structured text with a schema_version stamp. l5xgit adds commit --acd, difftool --acd and restoreacd --acd. ACD conversion needs Studio 5000 plus the SDK, and projects that fail verification cannot be converted. Source-protected content re-encodes on every export, so it always looks changed: label it 'protected' and leave it out of diff alerts.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/rockwellautomation/ra-logix-designer-vcs-custom-tools))
- Denetim: kritik, ayrıca doğrulanmadı

### 25. Vendor tools differ in whether they work unattended, which decides the agent design.

A commercial backup product's table for non-interactive service backups: Studio/RSLogix 5000 supported; STEP 7 5.x supported; TIA Portal unsupported but planned; RSLogix 500 and PanelView ME unsupported and not planned. Those last three need a logged-in, unlocked desktop session. For TIA it drives the user interface even though it requires Openness group membership, which suggests testing a pure Openness upload before promising unattended TIA backup. Its supported versions are STEP 7 5.6 SP2 to 5.7 SP3, TIA to V21, RSLogix 500 v8 to v12 for device backup and Logix up to v38.

- Kanıt: topluluk ([kaynak](https://docs.copia.io/docs/devicelink/sitesandagents/agents/running-the-agent-as-a-windows-service))
- Denetim: kritik, ayrıca doğrulanmadı

### 26. PanelView Plus runtime files can be pulled without Rockwell software through pymeu; PanelView 5000 cannot be handled that way.

pymeu (Python, MIT, 238 commits, works over pylogix or pycomm3): terminal info, Upload, Upload All, Download, Reboot. MEUtility covers native ME terminals; PanelView Plus 7 Series B has only an experimental firmware function (CFUtility). Terminal model and firmware compatibility is not stated in the README. The result is .MER, not .APA. A Go emulator, complacentsee/me_tu_uploademu, simulates a PanelView Plus 6 for identification, file listing and upload, which is useful for our test bench, but it states no licence. The emulator notes that ME service classes 0x4FD to 0x4FF are not answered on its PanelView 5000 model.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/aawilliams85/pymeu))
- Denetim: kritik, ayrıca doğrulanmadı

### 27. SLC 500 and MicroLogix allow identity, file directory and data-table reads, but not a restorable program.

pycomm3 SLCDriver sends PCCC inside CIP. get_processor_type uses CMD 0x06 FNC 0x03 (diagnostic status); get_file_directory reads file 0 with FNC 0xA1; data uses CMD 0x0F with FNC 0xA2 read and 0xAB write. Directory layouts for 1761, 1762 and 1764 are marked untested. Hashing the file directory detects changed file sizes, not logic edits of equal size. Program backup needs RSLogix 500 (.rss), which has no unattended route that I could find. Data-table snapshots remain useful as recipe or setpoint backup.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/ottowayi/pycomm3/master/pycomm3/slc_driver.py))
- Denetim: kritik, ayrıca doğrulanmadı

### 28. For the CIP core, libplctag is the actively maintained choice; pycomm3 is a reference only.

libplctag: C with wrappers, dual MPL-2.0 or LGPL-2+, v2.7.4 on 27 Dec 2026. Covers ControlLogix, Micro850, PLC-5, SLC, MicroLogix, a DH+ bridge, Omron NX/NJ and Modbus TCP; @identity tags and tag/UDT listing as JSON. pycomm3: 1.2.16, 22 Dec 2025, MIT, README says no longer actively developed. pylogix: Apache-2.0, Python, 0.7.10 shown in its README, 713 commits, Micro800 flag. S7netplus: .NET, 0.20.0, last updated Aug 2023, so avoid it for new work. libplctag's page does not describe arbitrary CIP requests, so the 0xAC probe may need pylogix or a small own client.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/libplctag/libplctag))
- Denetim: ayrıca doğrulanmadı

### 29. Micro800, PanelView 5000 and FactoryTalk View command-line facts could only be seen as search excerpts and must be verified before promising features.

Micro800: FactoryTalk Design Workbench (launched Nov 2025) imports CCW v22/v23 projects and is positioned as the next-generation tool. SD plug-in 2080-SDMEMRTC-SC backs up and restores the program and uses ConfigMeFirst.txt; its on-screen buttons need Remote Program mode. No scripting API was found for either tool. PanelView 5000: View Designer has an 'Upload Runtime Application' wizard that recovers a .VPD; no automation found. FactoryTalk View command line: DistributedApplicationManager.exe with a JSON file covers SE archives (.apb) only; for ME only wizard steps were found, and MER to MED restore needs a file from v5.00 or later.

- Kanıt: çıkarım
- Denetim: kritik, ayrıca doğrulanmadı

## Öneriler

- Define four backup classes and show them on every device: A restorable image (S7-1500/G2 Web API, SAT, SD card), B editable source (TIA, STEP 7 or Logix project), C compiled blocks (S7-300/400), D runtime or data only (.MER, SLC tables). Never call C or D a full backup.
- Build native drivers in this order: Siemens Web API, CIP Identity plus the 0xAC probe, classic S7 for S7-300/400, then pymeu for PanelView Plus. These need no vendor software and give immediate value after a one-click install.
- Ship vendor automation as optional worker processes on the customer's licensed engineering PC: one .NET Framework 4.8 worker for Openness V21, a separate build for older TIA versions, one .NET 10 worker for the Logix Designer SDK. The core talks to them through a local job queue, so a crash or licence error never stops the core.
- Poll cheap fingerprints often and run heavy uploads only on change: Project.ReadInformation checksums, Openness fingerprints, 0xAC attributes or AuditValue, S7-300/400 block information. Store fingerprints with each git commit so changes made outside the product become visible.
- Use official text formats for git: SIMATIC SD for S7-1200/1500 and Rockwell's l5xplode/l5xgit for Logix. Keep the native archive (.zapXX, .ACD) beside them as the restore master in large-file storage.
- Treat every backup that can stop or restart equipment as a maintenance job with explicit approval: Siemens panels always, S7-1500/G2 below FW V4.2 because it needs STOP. Show the expected interruption before starting.
- Implement restore as a guided state machine with pre-checks for CPU type, firmware, F-signature, STOP state and interface, plus a fresh backup beforehand. Release it later than backup.
- Return 'protected' as a normal status for read passwords, know-how protection, Logix source protection and CIP status 0x10. Do not retry with other methods.
- Use least-privilege accounts: a Web API user with read_diagnostics only for monitoring, and a separate one with backup_plc for backup jobs. Pin the PLC certificate on first contact.
- Make DCP optional and detect an existing Npcap instead of bundling it. Offer discovery by IP range over TCP 102, 443 and 44818 as default, started only by the user and rate limited.
- Do not require PUT/GET on S7-1200/1500 and advise against enabling it. Keep S7CommPlus drivers out of the default install until licence, stability and customer acceptance are settled.
- Plan simulators early: a python-snap7 server for S7-300/400, S7-PLCSIM Advanced or a mock JSON-RPC server for S7-1500, a CIP Identity and 0xAC mock for Logix, and a PanelView Plus emulator written or licensed properly.

## Açık sorular

- Does Openness StationUpload work with TiaPortalMode.WithoutUserInterface in a Windows service session for V19 to V21.1, and which CPU families does V21 accept? The pages read do not say.
- Is there a documented ProSave command line? None was found. If not, is the SAT SDK the only automated panel route, and what are its licence, price, redistribution terms, Unified support and current version?
- Which Web API methods does a first-generation S7-1200 on FW V4.5 to V4.7 offer, in particular backup? The Siemens client library lists the family, but the current manual covers only G2 and S7-1500.
- Do the class 0xAC attributes change on a logic-only online edit without tag changes on 5380, 5580 and 5590? This needs a bench test. Can AuditValue be read by CIP without a GSV rung?
- What is the exact upload method, licence entitlement and release date of Logix Designer SDK 3.00.00? Rockwell's site refused direct fetching (HTTP 403), so someone should read the guide and release notes in a normal browser.
- LOGO! and S7-200 SMART: the manuals exceeded the fetch size limit, so program transfer, SD card and access-protection rules are unverified. Assume vendor software is needed for program upload until checked. A LOGO! 9 manual dated 04/2026 exists and is missing from the catalogue.
- Can Micro800 programs be transferred by any scripted route in CCW or FactoryTalk Design Workbench, or only by hand and through the SD plug-in?
- What exactly does S7CommPlus GetBlockContent return (source, compiled code, interface), and is its use acceptable to customers under Siemens terms? Legal review is advised before shipping it.
- Which licence does pnio-dcp carry, and does the Npcap free-use limit fit plants with more than five collectors?
- Which TIA, STEP 7 and Studio 5000 versions, licences and controller firmware levels does the target plant own? This decides which vendor workers to build first.
