# Schneider, ABB, Weintek, FATEK, LS ve CODESYS erişimi

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

Read-only identity and status is feasible for every family here with small in-house clients: Modbus FC43/14, FATEK 40H/53H, LS XGT 0xB0, Weintek system registers, UMAS 02/03/04.

Unattended program backup is much less even:
- Scriptable with vendor-documented tools: M340/M580 (UlUmas.exe), M221 (TransferToolBasic, USB only), all CODESYS-based devices (CODESYS, Machine Expert, Automation Builder with --noUI --runscript and upload_source), M241 (FTPS file copy).
- No CLI or SDK found: Weintek Utility Manager, FATEK WinProLadder/FvDesigner, LS XG5000/XP-Builder, ABB PB610. Plan assisted backup, optional UI automation, or a watched folder.

Two assumptions in the brief do not hold:
- Weintek FTP exposes only history and recipes, not the project.
- A CODESYS source upload works only if source was downloaded to the controller beforehand.

Change fingerprints exist for M340/M580 (UMAS status blocks), Weintek (checksum and compile time), M241 (Application.crc) and LS (online-edit flags). FATEK needs an upload and hash.

CODESYS Control has a critical unauthenticated flaw (CVE-2026-127148, 30 Nov 2026), so runtime version should be a health check.

No device was contacted. Everything is from documents or source code and still needs simulator or bench tests. Several vendor PDFs were read from distributor mirrors.

## Bulgular

### 1. M340/M580: Unity Loader ships a documented command-line tool, UlUmas.exe, that can upload the application unattended.

Syntax: UlUmas -a:<IP|host> -s:<script> -l:<log>. USB uses reserved address 90.0.0.1. Script commands: Open, Close, U1App (upload app), D1App (download app, which automatically stops the PLC), U1Dat/D1Dat (data), PlcInf, AppInf, DatInf, CompDat, Mirror, Run, Stop, Bye. The command table prints U1App/D1App, while the example script reads UlApp/DlApp, so check the exact letter on a real install. There are no confirmation prompts. Output is .STA (opens in the IDE) only if Upload Information was embedded and is current; otherwise .STM (restorable, not editable). An online change without refreshing upload information also gives .STM. Manual 33003805, 06/2015. Only one of Unity Pro or Unity Loader can be connected at a time.

- Kanıt: üretici belgesi ([kaynak](https://media.distributordatasolutions.com/schneider/2016q2/882ecef5c053edcbe4b439a6511b7087be7cc0ed.pdf))
- Denetim: kısmen doğru. The 06/2015 manual (33003805, pp. 27-28, 51-55) confirms UlUmas.exe, its syntax, automatic stop on download and the one-tool-at-a-time limit. The table uses U1App/D1App while the example uses UlApp/DlApp, so the exact spelling must be tested. Currency is NOT proven: Schneider is replacing Unity Loader with EcoStruxure Automation Device Maintenance (EADM), search excerpts say M580 V4.xx firmware needs EADM, and other Schneider notes tie UlUmas to Quantum/Premium. Do not base M580 backup on it without a test. This is the claim's own source; no second source confirmed the syntax.

### 2. UMAS (Modbus function 0x5A on TCP 502) has an open specification in Apache PLC4X that covers read-only identity and status.

The mspec defines 0x01 InitComms (max frame size, firmware), 0x02 PLC identification (ident, model, com version, hardware version, hostname, memory banks), 0x03 project info (returned as raw bytes), 0x04 PLC status (block array) and 0x06 memory card info. It also defines dangerous functions, so allowlist only 01/02/03/04/06 and never send 0x10 reservation, 0x23/0x25 writes, 0x30-0x35 transfer or 0x40/0x41 start/stop. Framing: 0x5A, session key byte, function, data; response status 0xFE is success and 0xFD is error.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/apache/plc4x/develop/protocols/umas/src/main/resources/protocols/umas/v1/umas.mspec))
- Denetim: doğrulandı. The specification file was opened and defines requests 0x01, 0x02, 0x03, 0x04 and 0x06; project and memory-card information stay raw bytes. The same file also defines write, start and stop codes, so the product needs its own allow-list. PLC4X's own page says there is no captured test data from real controllers, so treat the field layout as unproven on hardware.

### 3. PLC4X derives a project CRC for M340/M580/Quantum from UMAS PLC status, which gives a cheap online-change fingerprint.

The Python driver sends 0x02 then 0x01 on connect. Before each operation it sends 0x04 and, if more than 3 blocks are returned, sets project CRC = blocks[3] + blocks[4]; a changed value triggers a re-read. Store the full raw block array rather than the sum. The PLC4X docs list M340, M580 and Quantum with Unity firmware, require the Data Dictionary for variable access, and say no captured test data exists, so this needs a real capture before it is trusted.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/apache/plc4x/develop/plc4py/plc4py/drivers/umas/UmasDevice.py))
- Denetim: doğrulandı. Confirmed as code: the CRC is the sum of blocks 3 and 4 when more than 3 blocks are returned, and a change triggers a re-read. It is not a vendor-documented checksum, and PLC4X has no captured data from real controllers. A sum of two values can also collide. Use it only as a hint to run a full comparison. PLC4X documents M340, M580 and Quantum and needs the Data Dictionary for symbols.

### 4. Control Expert defines a four-part application signature CID-MID-AID-LID that says what kind of change occurred.

CID is fixed at creation. MID is a new random value on every modification and rebuild. AID is generated by the PLC for minor changes such as a %KW edit or save_param. LID changes only when the variable layout changes. It is shown on the PLC screen in Control Expert. The FAQ does not say whether it can be read by system word or DDT, and its mapping to the UMAS status blocks is unknown.

- Kanıt: üretici belgesi ([kaynak](https://www.se.com/us/en/faqs/FA371483/))
- Denetim: ayrıca doğrulanmadı

### 5. M221: a documented console tool uploads and restores the application without the IDE, but only over USB.

TransferToolBasic -f<script> -l<log>, installed with Machine Expert - Basic. Script is UTF-8. Commands: upload <file.smbk>, download <file.smbk> (controller must be STOPPED), backup/restore (MW|M) first last file.csv, update <firmware.mfw>, onerror STOP|CONT. Each step prints OK or NOK in the log, which can be parsed. The 12/2018 guide (EIO0000003441) says a USB cable is mandatory, so a central server cannot do this over Ethernet. It fits a maintenance laptop or an edge agent at the panel.

- Kanıt: üretici belgesi ([kaynak](https://cdn.i-pulse.nl/isotron/production/products/2616/EcoStruxure%20Machine%20Expert%20-%20Basic%20-%20Transfer%20Tool_User%20Guide.pdf))
- Denetim: kısmen doğru. A Schneider FAQ independently confirms the console tool, application upload/download, firmware update, data backup/restore and the USB requirement. The exact command syntax and log format could not be checked because the PDF did not open. No newer edition was found that adds Ethernet, but that was not ruled out.

### 6. M221: state is mirrored in a Modbus-readable register, and the SD script and clone behaviour is fully documented.

%SW6, mirrored at %MW60012: 0 EMPTY, 2 STOPPED, 3 RUNNING, 4 HALTED, 5 POWERLESS. %SW7 bits: 2 SD present, 4 RAM application differs from non-volatile, 7 reserved by the IDE, 8 application protected. %SW14 is the commercial version and %SW15-16 the firmware. FC43/14 (regular service) is listed in the Modbus serial table; TCP support should be tested. Script.cmd (ANSI) supports Download, Upload and Delete on /usr/app/*.smbk, /usr/cfg/Machine.cfg, /usr/mem/Memories.csv and /sys/log/PlcLog.csv; results go to script.log. Clone needs an empty card not named DATA, takes 2-3 minutes and is blocked when the application is password protected.

- Kanıt: üretici belgesi ([kaynak](https://download.se.com/doc/EIO0000003297/M221-Programming-Guide-EN-EIO0000003297-04.pdf))
- Denetim: doğrulandı. Checked in a different copy and edition (EIO0000003297.03, 03/2024, pp. 135, 139-148, 175-176): %SW6 at %MW60012 with states 0/2/3/4/5, %SW7 bits 2, 4, 7 and 8, %SW14 and %SW15-16, FC43/14, ANSI Script.cmd, all file paths and script.log. NUANCE: with a protected application the clone runs but does not copy the application, so a clone card can look complete and be missing the program. Not seen: the card-name rule and the 2-3 minute duration.

### 7. M241: boot application and stored source are plain files reachable by FTPS, so backup and fingerprinting do not need the IDE.

/usr/App holds Application.app, Application.crc, Application.map and optionally Archive.prj (source, only if it was downloaded). /usr/Cfg holds post-configuration, /usr/Log logs, /usr/Rcp recipes, /usr/Syslog diagnostics. Explicit FTPS is the default; plain FTP needs post-configuration parameter 1106 = 0. Access follows controller user rights. FC43/14 returns vendor, product code (e.g. TM241CE24T) and aa.bb.cc.dd revision. SD clone: FAT/FAT32 card labelled CLONExxx, 2-3 minutes. Online changes are not in the boot application until it is recreated, so Application.crc can lag behind the running code. M251/M262 are likely similar but were not checked.

- Kanıt: üretici belgesi ([kaynak](https://jgautomatisatie.be/wp-content/uploads/2024/02/Schneider-Modicon_M241-Programming-Guide-EN-EIO0000003059-07.pdf))
- Denetim: doğrulandı. Guide pp. 25, 99, 110, 151, 183, 190: application files under /usr/App, an optional source archive (Archive.prj), explicit FTPS by default, and FC43/14 over TCP with product code and revision. The source archive exists only if someone stored it, so report 'boot application only' when it is missing. That online changes may not be in the boot application was not checked. Same source as the claim.

### 8. Schneider Controller Assistant has a command line for controller info and full image save/load on M241/M251/M262 and PacDrive.

Example: ControllerAssistant.exe -username U -password P -getcontrollerinfo etcp4://192.168.3.40. The V2.0 release notes also name -savecontrol and -loadcontrol, which need ReadOnlineUserRightsManagement<Ignore|Read> or WriteOnlineUserRightsManagement<Keep|Overwrite|Restore>, plus -UserRightsManagementPassword for Read and Overwrite. The full argument list is in the Controller Assistant online help, which was not opened. This is the best candidate for a true image backup in this group.

- Kanıt: üretici belgesi ([kaynak](https://pdf.datasheet.live/d0eb920a6b7b48710f3271a51b61c88e.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 9. CODESYS supports headless scripts, and the same options exist in ABB Automation Builder and Schneider Machine Expert.

CODESYS.exe --profile="..." --noUI --runscript="full\path.py" --scriptargs:'...'. Also --textPrompts, --enablescripttracing, --projectarchive, and --compare with ignore whitespace/comments/properties. Without --textPrompts, prompts are answered with defaults, so scripts must avoid prompting calls. --ForceDisconnectAfterInactivity closes idle online sessions. Requires a Windows machine with the vendor IDE installed. One open-source wrapper reports that exit codes are unreliable, so judge success from the script's own result file.

- Kanıt: üretici belgesi ([kaynak](https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_commandline.html))
- Denetim: kritik, ayrıca doğrulanmadı

### 10. The CODESYS Scripting Engine has a documented source upload call and controller file access.

ScriptOnlineDevice.upload_source(archive_path) and download_source(bCompact, additional_items) since 3.5.4.0; upload_file, download_file and get_file_list_of_directory since 3.5.9.0; set_default_credentials and set_specific_credentials since 3.5.3.0; connect since 3.5.2.0. Wrap create_online_device() in a with block. ScriptDeviceObject.set_gateway_and_ip_address(gateway, ip, port=11740) exists since 3.5.8.0. OnlineChangeOption: Never 0, Try 1, Force 2, Keep 3. Scripts run on the bundled IronPython 2.7. Use upload_source and file reads only for backup; do not call login() on a backup path.

- Kanıt: üretici belgesi ([kaynak](https://content.helpme-codesys.com/en/ScriptingEngine/ScriptOnline.html))
- Denetim: kritik, ayrıca doğrulanmadı

### 11. CODESYS V3 network ports are officially documented, and discovery uses UDP while direct access uses TCP 11740.

UDP 1740-1743 (not reconfigurable) and TCP 11740 for the runtime programming interface, TCP 1217 gateway, 8080/443 WebVisu, 4840 OPC UA, 1205-1207 redundancy, 22350 CodeMeter, 160/161 SNMP. For firewalled plants, connect by IP on TCP 11740 instead of scanning.

- Kanıt: üretici belgesi ([kaynak](https://api-de.codesys.com/fileadmin/user_upload/CODESYS_Group/Ecosystem/Up-to-Date/Security/CODESYS-Security-Whitepaper.pdf))
- Denetim: ayrıca doğrulanmadı

### 12. CODESYS Control has a critical unauthenticated remote code execution flaw published on 30 November 2026.

CVE-2026-127148, CVSS 9.8, in CmpChannelMgr, plus four lesser CVEs. Affected below 3.5.22.50 (Control RTE/Win, Development System, Gateway, HMI) and below 4.24.0.0 (Linux and embedded runtimes). 3.5.22.50 is available; 4.24.0.0 was planned for December 2026 and its release is unconfirmed. The backup worker's own CODESYS IDE and Gateway must also be patched. Whether and when ABB, Schneider and Weintek ship fixed derivatives was not checked.

- Kanıt: üretici belgesi ([kaynak](https://certvde.com/en/advisories/VDE-2026-169/))
- Denetim: kritik, ayrıca doğrulanmadı

### 13. ABB AC500 V3 stores the project archive in controller memory only after an explicit source download.

Application note 3ADR010267 (Automation Builder 2.1.0 or newer): Online > Source Download to connected Device places the archive in the PlcLogic directory, visible under the device's Files tab. File > Source Upload retrieves it with no project open. This matches the CODESYS scripting calls, so AC500 V3 can share the CODESYS adapter. On the SD side, a V3 boot project needs Application.app and Application.crc, driven by SDCARD.INI with results in SDCARD.RDY.

- Kanıt: üretici belgesi ([kaynak](https://library.e.abb.com/public/513b98439b8a41df9e844f275d63a04b/AC500%20-%20Application%20Note%203ADR010267.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 14. The CODESYS 2.3-style tool documented by ABB has a batch mode that can open the project from the connected PLC.

codesys.exe <project.pro> with /batch (no UI, returns first error code), /cmd <file>, /openfromplc, /online, /run (valid only with /online), /out <log>, /noinfo, /show hide, /password. The page describes the AC500-S Programming Tool; applying it to all AC500 V2 CPUs is an inference to test. Never emit /run from a backup job.

- Kanıt: üretici belgesi ([kaynak](https://help.plc.abb.com/commandlinecommands.html))
- Denetim: ayrıca doğrulanmadı

### 15. ABB CP600 project upload goes through PB610 Manage Target and is password protected; no command line was found.

Run > Manage Target > Retrieve Projects > Upload Project; a password is required from v1.90 build 608. The copy lands in the user's PB610 workspace under Uploaded\<IP>\workspace\<project>, which a folder watcher can pick up and commit. Older port table: 80 and 21/tcp, 2100/tcp board management, 16384-17407/tcp passive FTP, 990/991/998/999 udp discovery, 5100/tcp JS debugger.

- Kanıt: üretici belgesi ([kaynak](https://library.e.abb.com/public/5feefbf93843477e8dcc8b33720614b2/3ADR059056M0201_PB610-B_Panel_Builder_600_EN.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 16. CP600-Pro exposes a web System Settings page for logs, services and OS components, but no documented full image backup.

https://IP/machine_config on 443 with admin and user accounts; the manual documents factory default credentials, so flag unchanged ones as a finding. It covers persistent log export, services (SSH, SNMP), and BSP component update with partition checks (Main OS, Config OS, boot loader). The manual describes updating components, not reading them out. Runtime plus project is delivered as a PB610 update package on USB.

- Kanıt: üretici belgesi ([kaynak](https://library.e.abb.com/public/8e6131d42b06480ca1629571f68e05c9/3ADR010108,%204,%20en_US.pdf))
- Denetim: ayrıca doğrulanmadı

### 17. Current JMobile runtime, the likely base of CP600, moved to HTTPS/FTPS and publishes its port list.

443/tcp HTTPS and 990/tcp FTPS for project management; 80 and 21 are deprecated; 18756-18759/tcp passive data; UDP 990-991 and 998-999 discovery by broadcast; 5900/tcp VNC with optional TLS; 48010/tcp OPC UA; 11740-11743/tcp CODESYS 3; 161/udp SNMP appears in the separate System Settings page. That CP600 firmware follows the same numbers is an inference from the matching web path and discovery ports.

- Kanıt: üretici belgesi ([kaynak](https://doc.exorint.net/jmobile/v4.07/en/Content/Manual/Ports%20Firewalling.htm))
- Denetim: ayrıca doğrulanmadı

### 18. Weintek FTP is for history and recipes only; the project file does not come out this way.

User uploadhis with the history upload password, port 21 (changeable). Folders: datalog, eventlog, recipe. Files can be read or updated but not deleted; USB/SD files are modifiable only if an option is enabled (off by default). Recipe is autosaved every minute, so writing recipe.rcp requires a reboot within one minute. File times are UTC+0. The manual documents a factory default password, so report it if unchanged.

- Kanıt: üretici belgesi ([kaynak](https://www.rusavtomatika.com/upload_files/documents/weintek/EBPro/UserManual/eng/UserManual_separate_chapter/Chapter-32-FTP-Server-Application-UserManual-eng.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 19. Weintek publishes separate port lists for the classic and cMT series, including discovery and project transfer.

cMT/cMT X: project upload/download and system settings on 80 and 443, HMI communication 8000, WebView 5800, VNC 5900, FTP 21, pass-through 2000, discovery 10275, cMT Diagnoser 8002 and 10463, cMT Viewer 10763. eMT/iE/XE/iP: project transfer 20248, HMI communication 8000, EasyDiagnoser 8001, EasyPrinter 8005, VNC HTTP 80 and 5800, viewer 5900, discovery 10275. The discovery payload format is not documented.

- Kanıt: üretici belgesi ([kaynak](https://dl.weintek.com/public/Document/FAQ/FAQ_34_TCP_Port_List_eng.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 20. Weintek system registers provide identity, health and a project checksum for change detection.

LW-9054 model ID (32-bit), LW-9026..9028 OS date, LW-9025 CPU load, LW-9135..9140 MAC, LW-9072 free space, LW-9100 project name (14 words), LW-9116 project size, LW-9120 EasyBuilder version, LW-9122..9124 compile date, LW-11440..11442 compile time, LW-10884 HMI name, LW-11155/11157 memory, LW-12752 project checksum (16 words). All are readable by macro and remote HMI. Availability varies by model.

- Kanıt: üretici belgesi ([kaynak](https://www.rusavtomatika.com/upload_files/documents/weintek/EBPro/UserManual/eng/UserManual_separate_chapter/Chapter-22-System-Registers-UserManual-eng.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 21. The Weintek Modbus server exposes LW 0-9998, so most identity registers are reachable by plain Modbus but the checksum is not.

The project must include a MODBUS Server device. LW n maps to 3x/4x n+1, so model ID LW-9054 is register 9055. Over TCP the server uses the HMI port, default 8000, not 502. Up to 64 clients. LW-12752 and LW-1144x fall outside the range, so copy them with a macro into low LW registers or use compile date plus size. Use only FC03/04: LB-9047/9048 can reboot the panel by a coil write. Enabling the MODBUS TCP/IP Gateway cancels this mapping.

- Kanıt: üretici belgesi ([kaynak](https://dl.weintek.com/public/PLC_Connect_Guide/MODBUS_Server_COM_Ethernet.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 22. Weintek cMT X can back up its project from the built-in web page; Utility Manager is documented as a GUI only.

EasyWeb 2.0 at https://HMI_IP/admin has Project Management with restart, update and back up, plus recipe and log backup. Password levels are System Setting, Update Project, History and User. Utility Manager uploads .exob/.cxob, shows a project checksum for cMT, and includes an HMI Information Collector (OS 20210705 or later). No command line, SDK or documented HTTP API was found for either tool, so unattended backup would need browser automation with the operator's credentials, and its stability is unproven.

- Kanıt: üretici belgesi ([kaynak](https://dl.weintek.com/public/cMT/eng/UserManual/UM020001E_cMT_X_Series_Easyweb_2.0_UserManual_eng.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 23. FATEK FBs/B1: commands 40 and 53 of the published protocol return run state and full CPU identity.

ASCII frame: STX, station (2 hex), command, data, LRC, ETX. Command 40 STATUS1 bits: 0 RUN, 2 ladder checksum error, 3 memory pack, 4 watchdog, 5 ID set, 6 emergency stop. Command 53 returns 64 status bytes: run bits plus battery low (bit 1), main unit type (00 MA, 01 MC), I/O points, OS version (40H = V4.0x), ladder size, I/O counts and register sizes. 4E is loopback. Never send 41 (RUN/STOP). No program CRC is available. An openHAB binding built on jfatek gives default UDP port 500 and serial 9600 7E1.

- Kanıt: üretici belgesi ([kaynak](https://www.esea.cz/support/fatek/FBs_Manual/Manual_2/Appendix1.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 24. FATEK M series has a separate documented binary protocol, so it needs its own framing in the adapter.

Request header 51H, response 52H, ID 10H, 2-byte length, payload (station, command, data), CRC-16 Modbus over length and payload, terminator 55 AA. Same command numbers as FBs: 40H brief status (RUN, battery low, ladder checksum error, SD card, watchdog, ID, emergency stop), 41H-49H, 4EH loopback, 53H detailed status (listed, but its layout is missing in v0.2 of 07/2024). The TCP port is not stated in the document.

- Kanıt: üretici belgesi ([kaynak](https://api.multiprojekt.pl/media/08_M_PLC_Binary_Communication_Protocol_User_Manual.pdf))
- Denetim: ayrıca doğrulanmadı

### 25. FATEK P5 HMI: upload and decompile are GUI steps in FvDesigner, with a USB method that needs no PC tool.

Upload over COM, Ethernet (scan or manual IP) or USB gives .cfrp; Decompile gives .fpj and fails if FvDesigner is older than the HMI firmware. System and project upload passwords are enforced. A USB stick with a folder named upload makes the panel offer to upload its project. FTP (default 21, separate read-only and read-write accounts) and VNC (configured port, next client uses port+1) must be enabled in the project or panel. No command line was found.

- Kanıt: üretici belgesi ([kaynak](https://resource.fatek.com/index.php/2026/11/17/p5hmi-fvd-en-21/))
- Denetim: kritik, ayrıca doğrulanmadı

### 26. LS XGT FEnet has a dedicated status request that returns CPU type, mode, error flags, OS version and online-edit flags.

TCP 2004 or UDP 2005. Status request 0x00B0, response 0x00B1, with 24 data bytes: slot info, _CPU_TYPE (offset 4, e.g. A001 CPUH, A002 CPUS), _PADT_CNF XG5000 connection (6), _SYS_STATE (8), _CNF_ER (12), _CNF_WAR (16), _VER_NUM as XXYY (20). _SYS_STATE bits: 0 RUN, 1 STOP, 2 ERROR, 3 DEBUG, 8-B RUN-edit started/checking/done/end. The edit-done flags are a change hint, not a checksum; no program CRC was found, so confirm changes by upload. Manual V2.21; 16-bit fields are little-endian on the wire.

- Kanıt: üretici belgesi ([kaynak](https://www.ls-electric.com/upload/customer/download/dbc9c02d-a85b-4708-8fd7-400d81f040c7/User%20Manual_XGT%20FEnet_V2.21.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 27. Every LS XGT response header already carries CPU series and run state, which also covers XGB where the status command is not documented.

20-byte header: LSIS-XGT plus two nulls, PLC Info (2), CPU Info (1), source (33h client, 11h PLC), invoke ID (2), length (2), position (1), checksum (1). PLC Info bits: 0-5 CPU type, 6 redundancy slave, 7 CPU error, 8-12 state (1 RUN, 2 STOP, 4 ERROR, 8 DEBUG). CPU Info: A0 XGK, A4 XGI, A8 XGR, B0 XGB(MK), B4 XGB(IEC). The XGB module manual lists only read (0x54) and write (0x58), so a single harmless read is enough. That module allows 4 XGT server channels, so keep one short connection per PLC.

- Kanıt: üretici belgesi ([kaynak](https://cdn.automationdirect.com/static/manuals/lselectric/xblemtausermanual.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 28. Open-source libraries exist for most protocols here, but several are new, unlicensed or lightly tested.

Apache PLC4X (Java/Go/Python, UMAS; v1.0.0 on 2026-09-07). pymodbus v3.17.0 (Python, 2026-12-23). opcua-asyncio v3.0.1 (Python, 2026-12-23). VagabondK.Protocols (C#, LGPL-2.1, Modbus and LS Cnet/FEnet, pushed 2025-08). ls-xgt-plc-tools (Python, MIT, XGT client plus PLC simulator, created 2026-12-20, no users yet). jfatek (Java, Apache-2.0, TCP/UDP plus status command 40, v3.0.1 on 2020-12-29, repo pushed 2026-12). CodesysV3Driver (.NET, LGPL-2.1, says not for production). PyXGT 1.1 (2023-11) declares no licence, so do not reuse it. Release dates come from the GitHub and PyPI APIs; licences for pymodbus and opcua-asyncio were not checked.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://api.github.com/search/repositories?q=xgt+fenet&sort=updated&per_page=30))
- Denetim: ayrıca doğrulanmadı

### 29. Open tools already turn CODESYS projects into git-friendly text, which can feed the diff view.

codesys-sync (PowerShell plus IronPython, Unlicense, pushed 2026-10): headless export, import, verify and build via --runscript; tested on 3.5.17 and 3.5.22; Windows only; judges success from logs because exit codes are unreliable. codescribe exports structured text, and in full mode native XML with derived ladder diagrams; it is toolbar-driven, not headless, and its licence was not confirmed. For FATEK, winproladder-mcp (Python, MIT, active December 2026) reads .ldr and generates .pdw offline.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/zhouyongh/codesys-sync))
- Denetim: ayrıca doğrulanmadı

### 30. Schneider M580 Ethernet modules answer Modbus FC43, but support on the M340 and M580 CPU ports is only claimed by secondary sources.

Schneider's FAQ covers BMENOC0301, 0311 and 0321: vendor name, product name, version and optional fields, with a Control Expert 14.1 example. A third-party article says CPUs answer too, and that X80 rack modules are not visible to a network query and must be read from the M580 web page or the IDE. Use FC43 first, then UMAS 0x02 as a fallback.

- Kanıt: üretici belgesi ([kaynak](https://www.se.com/us/en/faqs/FA406524/))
- Denetim: ayrıca doğrulanmadı

### 31. No command line, SDK or COM interface for LS XG5000 or XP-Builder was found; only GUI upload is documented.

XG5000 V4.82.1 (July 2026) is reported as current in search results. The only programmatic hook seen was an API for the simulator, which helps testing but not backup. XP-Builder Ethernet transfer defaults to port 2143 according to a search excerpt that was not opened. Absence of evidence only: ask the vendor before designing around it.

- Kanıt: çıkarım
- Denetim: kritik, ayrıca doğrulanmadı

## Öneriler

- Give each device profile a backup level: A unattended over network (M241 by FTPS; CODESYS, Machine Expert and AC500 V3 by script; M340/M580 by UlUmas), B unattended but local (M221 by USB agent or SD card), C assisted (Weintek, FATEK, LS, CP600 with guided steps and a watched import folder). Show the level in the UI so users do not expect one-click upload everywhere.
- Build one CODESYS adapter shared by CODESYS, Machine Expert, Automation Builder V3 and Weintek CODESYS targets. Call set_gateway_and_ip_address, then upload_source, then list and copy files, and write a JSON result file instead of trusting the exit code.
- Run vendor tools in a separate Windows worker service, one job at a time per IDE. The Linux edition should call a remote Windows worker for these brands. Users supply their own licensed vendor software; do not redistribute it.
- Write small native read-only clients in the core for FC43/14, FATEK 40H/53H (ASCII and M-series binary), LS XGT header and 0xB0 status, and UMAS 01/02/03/04/06. Enforce a function-code allowlist in code so start, stop, reserve and write functions cannot be sent.
- Store a fingerprint record per device with method, raw bytes, time and confidence. Methods: UMAS status blocks, Weintek compile date, size and checksum, Application.crc, LS edit flags, or upload hash. A changed fingerprint should trigger a backup job, not be reported as a confirmed program change.
- Check at onboarding whether source is really recoverable: Upload Information for Control Expert, Archive.prj for M241, a stored archive for CODESYS and AC500 V3, Include Upload Project for LS HMI. Warn clearly when only a runtime binary can be restored.
- Report 'protected' and stop whenever a password, upload lock or user-rights refusal is met. Do not offer the vendor reset procedures from inside the product.
- Add health checks for risky settings: factory default passwords on Weintek and CP600, plain FTP on M241, VNC enabled, and CODESYS runtime below 3.5.22.50 or 4.24.0.0.
- Build simulators first from the documented frames: FATEK 40/53, XGT header and status, Modbus FC43, Weintek LW map, M241 file tree over FTPS. ls-xgt-plc-tools (MIT) can serve as an independent cross-check for XGT.

## Açık sorular

- Does UlUmas or Unity Loader still work with M580 firmware 4.01 and later? Search excerpts say EcoStruxure Automation Device Maintenance is required there for firmware, but project upload was not confirmed. No command line for that tool was found.
- What is the full Controller Assistant argument list, and can -savecontrol run without any prompt on M241, M251 and M262?
- Do UMAS status blocks 3 and 4 change on every online edit, and how do they relate to CID-MID-AID-LID? This needs a capture from a real M340 or M580, or a trusted simulator.
- Do recent M340/M580 firmware versions with security features enabled still answer UMAS identity requests without a session?
- What HTTP requests does the cMT X web page use for project backup, and does Weintek permit scripted use? No public API was found.
- What is the payload of Weintek discovery on port 10275? If undocumented, use manual IP entry plus Modbus registers.
- Which TCP port and which detailed status layout (53H) does the FATEK M series use? The published protocol document gives neither.
- Do WinProLadder, UperLogic, FvDesigner, XG5000 or XP-Builder have any undocumented or partner-only automation interface? Only the vendors can answer.
- Which online fingerprint does CODESYS expose at runtime (code or data ID, application CRC)? No official page was found; reading Application.crc is the current fallback.
- Do the OPC UA servers on M262, M580 and AC500 V3 fill in the OPC UA DI nameplate (serial number, software revision)? Not verified per model.
- Can a CP600 panel image be read out at all, or is recovery always BSP package plus project? The manual documents only component updates.
- Has CODESYS 4.24.0.0 shipped, and when do ABB, Schneider and Weintek release fixed versions for CVE-2026-127148?
- The Firecrawl service was out of credits during this research, so some pages behind bot protection (several Schneider help pages, manualslib) could not be opened.
