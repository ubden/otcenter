# Mitsubishi, Omron ve Delta erişimi

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

Unattended program backup without the vendor IDE is realistic for four groups:
- Mitsubishi Q, L and iQ-R: SLMP file commands 1810-182A. Built-in FTP on Q.
- Omron CS, CJ and CP: FINS 0201/0306, or copy to memory card and fetch.
- Omron NJ/NX: SD backup triggered by a system variable, then FTP pickup. External triggering is unconfirmed.
- Mitsubishi plants with a GOT: the GOT backs up many MELSEC CPUs itself.

FX5 lists no SLMP file commands and its FTP server reaches only the SD card. No documented Delta DVP/AS program read over Modbus was found, so Delta should be status monitoring plus import of IDE or SD files.

No documented vendor command line for unattended upload was found. MX Component has no program transfer. GX Works3 ships an undocumented COM interface that lists Upload and Download methods; nobody has published a test of them.

Cheap change fingerprints exist: SLMP directory timestamps, FINS block hashes, and the FINS write-access log.

libfins (MIT, archived this week) already covers FINS program and file commands. No library was found for the SLMP file commands.

Confidence is lowest on Delta AS registers, iQ-R file scope and NJ/NX remote triggering, because several vendor manuals could not be opened. Nothing was tested on hardware.

## Bulgular

### 1. SLMP Read Type Name (0101) identifies a MELSEC CPU but gives no firmware version

Command 0101, subcommand 0000. Response is a 16-character space-padded model name plus a 2-byte model code. Examples: Q03UDVCPU 0366H, Q06UDVCPU 0368H, L02CPU 0541H, L26CPU 0545H, R00CPU 48A0H, R04CPU 4800H, R08CPU 4801H, R120CPU 4804H, R04ENCPU 4805H, L04HCPU 48C0H. An iQ-R reached through a non-iQ-R station can appear only as a generic RCPU (0360H). Firmware must come from another source.

- Kanıt: üretici belgesi ([kaynak](https://www.mitsubishielectric.com/dl/fa/document/manual/plc/sh080956eng/sh080956engl.pdf))
- Denetim: doğrulandı. SLMP reference manual printed pp. 137-140 viewed: 16 characters padded with 20H plus a 2-byte model code, no firmware field. The FX5 SLMP manual (pp. 109-110) and the independent pymcprotocol code show the same layout. Identify by code, not name: a generic 'RCPU'/0360H can come back when connected through a non-iQ-R station.

### 2. SLMP has no dedicated read-RUN-state command, so state must come from special registers

The SLMP command list has Remote Run 1001, Stop 1002, Pause 1003, Latch Clear 1005, Reset 1006 and Clear Error 1617, all of which change the CPU. From general knowledge, SD203 holds operating status and SD0 the latest self-diagnosis error on Q/L/iQ-R. These addresses were not checked against a CPU manual and need confirmation per family.

- Kanıt: çıkarım
- Denetim: kısmen doğru. The missing read-state command is confirmed from the manual's command list (pp. 30-34). SD203 as operating status is supported for Q and iQ-R only through search excerpts of manual mirrors: low bits 0 RUN, 2 STOP, 3 PAUSE, upper bits the cause. SD0 as latest error is similarly supported. SD203 on FX5 and L was not verified. Clear Error 1617 is marked not usable for iQ-R/iQ-L and Q/L CPU modules, so it does not belong in the list of commands that change those CPUs.

### 3. SLMP file commands allow IDE-free program and parameter backup on Q, L and iQ-R/iQ-L

1810 read directory, 1811 search, 1820 new, 1822 delete, 1824 copy, 1825 attribute, 1826 date, 1827 open, 1828 read, 1829 write, 182A close. Subcommand 0000/0004 for Q/L (8.3 names), 0040 for iQ-R/iQ-L (UTF-16 path). Reads are at most 1920 bytes each, so loop by offset. Drives on iQ-R/iQ-L: 2 SD card, 3 device/label memory, 4 data memory, control files under $MELPRJ$. Drives on Q/L: 0 program memory, 1 SRAM card, 2 flash/ATA/SD, 3 standard RAM, 4 standard ROM. The manual describes external backup, requires all $MELPRJ$ files to be saved and restored together, forbids editing them, and warns some iQ-R/iQ-L file types are not reachable. Password-protected files must be reported as protected.

- Kanıt: üretici belgesi ([kaynak](https://www.mitsubishielectric.com/dl/fa/document/manual/plc/sh080956eng/sh080956engl.pdf))
- Denetim: kısmen doğru. Manual pp. 34, 146-149, 157, 192-193 confirm the commands, the backup purpose, the save-all-of-$MELPRJ$ rule, the no-editing rule and 1920 bytes per read. CORRECTION: subcommand 0040 applies only to 1810-1827 on iQ-R/iQ-L; 1828, 1829 and 182A use 0000 on every family. 0004 is only for 1822, 1824, 1825 and 1827 and cannot address QCPU. Read offsets must be even. The UTF-16 path detail was not verified. A complete restore this way is not proven on hardware; ship it as experimental.

### 4. SLMP directory listing is a cheap program-change fingerprint for Q, L and iQ-R

Each 1810 directory entry returns file name, attribute, last edit date, last edit time and size. Polling this and pulling file contents only when an entry changes avoids full uploads. Date accuracy depends on the PLC clock, so confirm a suspected change with a content hash.

- Kanıt: üretici belgesi ([kaynak](https://www.mitsubishielectric.com/dl/fa/document/manual/plc/sh080956eng/sh080956engl.pdf))
- Denetim: doğrulandı. Manual p. 162 (iQ-R/iQ-L layout viewed): name, attribute, last edit time and date, size. Long listings need several requests and include '.' and '..' entries. The Q/L response page was not viewed. Whether an online change always updates the date is unproven, and the PLC clock can be wrong, so confirm with a content hash.

### 5. FX5 (iQ-F) SLMP lists no file commands, so program backup needs another route

The FX5 SLMP manual lists device access, 0101, self test 0619, clear error 1617, remote control 1001-1006 and password lock 1631/unlock 1630, but nothing in 1810-182A. Model codes also distinguish I/O count and output type: FX5U-32MR/ES 4A21H, FX5U-32MT/ES 4A29H, FX5UC-32MT/D 4A91H, FX5UJ-24MR/ES 4B0DH, FX5S-30MR/ES 4B4EH. 1E frames need FX5U/UC firmware 1.210 or later. FX5-ENET needs CPU firmware 1.240 (FX5UJ 1.010).

- Kanıt: üretici belgesi ([kaynak](https://dl.mitsubishielectric.com/dl/fa/document/manual/plcf/jy997d56001/jy997d56001k.pdf))
- Denetim: doğrulandı. FX5 SLMP manual opened. The contents and the full 3E command table in Appendix 2 (p. 150) list device access, 1001-1006, 0101, 0619, 1617, 1630 and 1631, with no 18xx file command. All five sampled model codes match p. 110. 1E frames need FX5U/UC firmware 1.210 (FX5UJ 1.030, FX5S from first release). The Ethernet module's SLMP function needs CPU firmware 1.240 (FX5UJ 1.010) plus module firmware 1.100. Firmware version is readable from module buffer memory Un\G30, not by SLMP 0101.

### 6. The FX5 built-in FTP server exposes only the SD card

TCP 20/21, off by default, vendor default login that must be changed, 900 s command timer. Only drive 2 (SD card) is reachable. Writing in RUN needs the online-change option, and parameter or program files on the card cannot be deleted in RUN. Other reserved ports: 5549-5569 system, UDP 61440/61441 SLMP function, 61450 CC-Link IE Field Basic, 80 web server, 123 SNTP.

- Kanıt: üretici belgesi ([kaynak](https://eu-assets.contentstack.com/v3/assets/blt5412ff9af9aef77f/blte2d7501d0c4c1e80/64636d6d94af7412ab62833a/FX5_User_s_Manual_(Ethernet_Communication).pdf))
- Denetim: doğrulandı. Manual pp. 136-140 and 146: SD card access only, off by default, a published default login that should be changed, 900 s command timer, writing in RUN needs the option, and parameter/program files cannot be deleted in RUN. Only one FTP client at a time, and existing files cannot be overwritten. PORT CORRECTION (p. 306): 61440/UDP is for iQ Sensor Solution and 61441/UDP for the SLMPSND instruction. 5549-5569 is not in that table; it lists 5560, 5561 and 5565/UDP and 5562/TCP, open by default. 80, 123 and 61450 match, and 502 is Modbus TCP. Same source as the claim.

### 7. QnUDE(H)/QnUDV CPUs offer FTP access to program files in RUN

Vendor manual hosted by a third party. FTP must be enabled in PLC parameters and allows one connection. Visible files include PARAM.QPA and IPARAM.QPA (parameters), *.QPG (programs, e.g. 0:\MAIN.QPG), *.QCD (comments), *.QDI (initial values) and SRCINF1M/2M (labels/source information). dir, get and mget work in RUN. Writing program memory needs STOP followed by a pm-write step. File passwords can block access: report protected.

- Kanıt: üretici belgesi ([kaynak](https://docs.traeger.de/_media/de/software/sdk/mitsubishi/mitusibish_qnucpu-users-manual-communication-via-built-in-ethernet-port.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 8. MELSEC discovery works by broadcast on UDP 5006 and 5000, but only inside one subnet

A commercial connector's documentation describes MELSOFT and SLMP broadcast searches on UDP 5006 and 5000, then TCP probes on 4998-5002, 5007, 5010 and 6000. The Q built-in Ethernet manual agrees that 5006/UDP and 5007/TCP are MELSOFT ports, that the CPU search does not cross routers, and that a parameter can make the CPU ignore searches. The broadcast payload is not documented in anything opened, so manual IP entry must always be available.

- Kanıt: topluluk ([kaynak](https://help.sia-connect.com/en_US/mitsubishi-melsec/configure-the-mitsubishi-melsec-connector))
- Denetim: ayrıca doğrulanmadı

### 9. iQ-R CPUs can back themselves up to SD card through special relays

Seen only in search excerpts of the CPU manual, not opened. SM1351 starts a backup, SD944 configures automatic backup, SD1350/SD1351 show progress, SD1353 sets the number of generations (1-100), and SD955-SD960 cover restore. Output includes $BKUP_CPU_INF.BSC and BKUP_CPU.BKD. If confirmed, the route is: set the relay over SLMP, then collect the folder over FTP or SLMP. Setting the relay is a write to the PLC and must be an explicit operator-approved action.

- Kanıt: topluluk
- Denetim: ayrıca doğrulanmadı

### 10. A GOT can act as the backup appliance for MELSEC PLCs, including FX5

GOT backup/restore covers iQ-R (not safety SF/PSF), Q (not redundant PRH), L, FX5, FX, motion, robots, C80/C70 CNC, FR-A800/F800 and MR-J4-GF. It saves programs, parameters, comments, initial values and file registers. Trigger-, weekday- or time-based automatic backup is available on larger models but not GT21/GS21. This is the best documented hands-off route for FX5. Folder and file names on the GOT storage were not found.

- Kanıt: üretici belgesi ([kaynak](https://www.mitsubishielectric.com/fa/products/hmi/got/pmerit/got2000/got_solutions/case_24.html))
- Denetim: kritik, ayrıca doğrulanmadı

### 11. The catalogue omits GOT3000 (GT37) and MELSEC MX Controller (MX-R/MX-F)

Mitsubishi bulletin GOT-A-0256-A (January 2026) covers the GOT FTP server function and names the GT37 of the GOT3000 series together with MX Controller MX-R and MX-F, and says FTPS is not supported with the GOT. An earlier bulletin lists the FTP server function on GT27, GT25, GT21 and older GT16/15/14 models. Both product families need library entries and drawings.

- Kanıt: üretici belgesi ([kaynak](https://www.mitsubishielectric.co.jp/fa/document/technews/got/got-a-0256/gota0256a.pdf))
- Denetim: ayrıca doğrulanmadı

### 12. MX Component cannot upload or download programs

The complete v4 function list covers open/close, device block/random/single access, buffer memory, clock, CPU type (GetCpuType), CPU status control (SetCpuStatus) and device monitoring. There is no program transfer function. It is commercial and Windows COM only, so it adds little over a native SLMP driver.

- Kanıt: üretici belgesi ([kaynak](https://eu-assets.contentstack.com/v3/assets/blt5412ff9af9aef77f/blt88e3a57780343861/6172069f39e7f70c7377f4c4/sh081085.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 13. GX Works3 ships an undocumented COM interface that lists PLC upload and download methods

GXW3Call.dll (32-bit COM, 302 methods, type library dumped from version 1.123D) lists OpenOnline, Upload, UploadProject, UploadExt, Download and IsPlcOnline. The project records measured results for offline methods such as SimpleVerifyProject (writes an XML compare report) and marks IsPlcOnline as working, but the online transfer methods have no measured result. The project states that the vendor does not document the interface. Wrapper gxw3call: Python, MIT, 0.1.1, 2026-11-17, 1 star. A local licensed GX Works3 is required.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/Wadangzz/py-gxw3call/HEAD/docs/API.md))
- Denetim: kritik, ayrıca doğrulanmadı

### 14. FINS 0501, 0502 and 0601 give full identity, rack inventory and status for CS/CJ/CP

FINS UDP or TCP port 9600. 0501 returns a 20-byte model, a 20-byte internal version, memory sizes and card type. 0502 returns the model of every unit, up to 25 per call (CPU, CPU bus units 10-1F, special I/O units 20-7F). 0601 returns running and battery flags, mode (00 PROGRAM, 02 MONITOR, 04 RUN), fatal and non-fatal error words, error code and a 16-byte message. Also 0620 cycle time, 0701 clock, 2102 error log. Host Link equivalents: MM model code, MS status, MF errors.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/w342_cs_cj_cp_nsj_communications_commands_reference_manual_en.pdf?v=1790943010))
- Denetim: kritik, ayrıca doğrulanmadı

### 15. FINS can read the whole user program and all parameters from CS/CJ/CP while running

0306 program area read: program number FFFF, start address a multiple of 4, at most 992 bytes per call, bit 15 of the returned length marks the last block. 0201 parameter read: 8010 PLC Setup, 8012 I/O table, 8013 routing tables, 8002 CPU bus unit setup, or 8000 for the whole area (8000 words). Refused when UM read protection or the transfer prohibition is set: report protected. 0307 write is limited to 996 bytes and PROGRAM mode.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/w342_cs_cj_cp_nsj_communications_commands_reference_manual_en.pdf?v=1790943010))
- Denetim: kritik, ayrıca doğrulanmadı

### 16. FINS can also copy the program to memory card and fetch the file, giving a restorable artefact

220C copies program area to file (allowed in RUN) and can compare file against program area. 220B does the same for parameters. 2201 lists files with date and size, 2202 reads a file, 2203 writes one. Disk 8000 is the memory card, 8001 is EM file memory. Copying to the card writes to the card, so treat it as a controlled action.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/w342_cs_cj_cp_nsj_communications_commands_reference_manual_en.pdf?v=1790943010))
- Denetim: kritik, ayrıca doğrulanmadı

### 17. FINS 2140 shows which network node last wrote to the PLC

The write access log holds the last 20 nodes with network, node and unit address, command code and timestamp. This helps attribute a program change to an engineering station. It identifies a node rather than a person.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/w342_cs_cj_cp_nsj_communications_commands_reference_manual_en.pdf?v=1790943010))
- Denetim: ayrıca doğrulanmadı

### 18. CS/CJ simple backup writes fixed-name files that can be recognised on import

DIP switch pin 7 plus holding the memory card power switch for 3 s backs up in any mode. Files include BACKUP.OBJ (program), BACKUP.STD (parameters), BACKUP.IOM, BACKUPIO.IOR, BACKUPDM.IOM, BACKUPE@.IOM and BACKUP@@.PRM (units), plus symbol, comment and program index files. Restore is pin 7 ON at power-up. AUTOEXEC.OBJ/.STD load automatically at startup, so warn users before placing such files on a card.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/w394_cs1_cj1_nsj_series_programmable_controllers_programming_manual_en.pdf?v=1))
- Denetim: ayrıca doğrulanmadı

### 19. CJ2M-EIP21 class units serve the memory card over FTP; older ETN21 units also do

CJ2M/CJ1W-EIP21: TCP 21, login set in the unit's FTP tab, folders \MEMCARD and \EM. CJ1W/CS1W-ETN21 (separate manual copy): one client at a time, folders /EM and /MEMCARD, and a factory default login without a password. Flag default FTP logins as a security finding. Source is a third-party copy of the vendor manual.

- Kanıt: üretici belgesi ([kaynak](https://cellphone.manualsonline.com/manuals/mfg/omron/cj2mcpu3.html?p=331))
- Denetim: ayrıca doğrulanmadı

### 20. NJ/NX full controller backup can be started by a system variable and restored from SD

Triggers: DIP switch 3 plus the button for 3 s; system variable _Card1BkupCmd.ExecBkup, watched through _Card1BkupSta.Active/.Done/.Err; or Backup Controller in Sysmac Studio. Output is Backup.dat plus two .ini files including RestoreCommand.ini, which selects what is restored. Contents include programs, variables, EtherCAT configuration, settings, motion and retained variables. Restore uses DIP 3 and 4 at power-on, _Card1PrgTransferCmd, or Sysmac Studio. Security settings can prohibit it: report protected. Whether the variable can be written from outside over CIP was not confirmed.

- Kanıt: üretici belgesi ([kaynak](https://automation-knowledge-base.omron.eu/support/solutions/articles/103000314503-controller-backup-and-restore-procedure))
- Denetim: kritik, ayrıca doğrulanmadı

### 21. The Omron NX built-in FTP server is off by default and exposes the SD card as MEMCARD1

Read in the NX-CSG320 manual, which is a communication unit and not an NJ/NX CPU. Control port 21 (configurable), data port fixed at 20, no default login name, login up to 12 characters, set in Sysmac Studio. Repeated reconnects can force a wait of about 10 minutes, so reuse sessions. A search excerpt of the NJ/NX CPU manual (W506) also shows FTP off by default, but that manual was not opened.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/z396_sysmac_nx_csg320_users_manual_en.pdf?v=2))
- Denetim: kritik, ayrıca doğrulanmadı

### 22. NJ/NX identity comes from EtherNet/IP ListIdentity, but the unit version does not

UDP 44818, vendor ID 47, returning product code, revision, serial and product name. NA HMIs, NY controllers and CJ EIP21 units answer too, and SNMP sysDescr is available on NJ, CJ2 and EIP21. Per this article the unit version is not in the reply and must come from project or configuration data. EtherCAT slaves are visible only through the master.

- Kanıt: topluluk ([kaynak](https://werkspilot.de/en/blog/omron-sbom-for-plant-builders/))
- Denetim: ayrıca doğrulanmadı

### 23. Delta DVP exposes firmware, error and scan time in special D registers, but no model code or checksum was found

DVP-ES2/EX2/SS2/SA2/SX2/SE: D1001 firmware version, D1002 program capacity, D1004 syntax error code, D1008 watchdog step address, D1010/1011/1012 current/min/max scan time in 0.1 ms, D1067 program execution error, D1068 its address, D1049 alarm number, D1121 slave address. M1000 indicates RUN, M1004 syntax error, M1008 watchdog. M1072 is a read/write RUN/STOP relay and must never be written by monitoring. Third-party copy of the vendor manual.

- Kanıt: üretici belgesi ([kaynak](https://manualsdir.com/manuals/76412/delta-dvp-es2-dvp-ex2-dvp-ss2-dvp-sa2-dvp-sx2-dvp-se.html?page=71))
- Denetim: kritik, ayrıca doğrulanmadı

### 24. DVP Modbus addresses can be derived from D0 = 0x1000 and M0 = 0x0800

By arithmetic: D1001 = 0x13E9, D1004 = 0x13EC, M1000 = 0x0BE8, M1072 = 0x0C30. The base addresses come from general knowledge and a search excerpt, not an opened address table. Verify against the DVP manual and a real unit before release.

- Kanıt: çıkarım
- Denetim: kritik, ayrıca doğrulanmadı

### 25. Delta AS status registers are only partly known

All from search excerpts, not opened. Modbus map: D0-D29999 at 0x0000-0x752F, SM0-4095 at 0x4000-0x4FFF, SR0-2047 at 0xC000-0xC7FF. SM215 is listed as the PLC running state, SM36 with SR36 is used for error log access, SM34 signals a wrong password. Whether SM215 is read-only, and which registers hold model and firmware, is unknown. The manual found is 17.8 MB and could not be read here.

- Kanıt: topluluk
- Denetim: kritik, ayrıca doğrulanmadı

### 26. Delta Ethernet modules are found by broadcast on UDP 20006

The IFD9507 manual says discovery needs UDP 20006 to be open in the firewall, and the DVPEN01-SL manual says the same. Built-in Ethernet on AS300 and DVP-SE CPUs is unconfirmed. The packet format was not found, so offer Modbus TCP probing of user-entered addresses as the fallback.

- Kanıt: üretici belgesi ([kaynak](https://www.manualsdir.com/manuals/74887/delta-electronics-ethernet-communication-module-ifd9507.html?page=23))
- Denetim: ayrıca doğrulanmadı

### 27. Delta DOP HMIs can be updated without the IDE by a prepared file or stand-alone downloader

DIAScreen/DOPSoft can create transfer data either as a USB/SD package the HMI installs itself, or as a stand-alone downloader executable. Creating them is an interactive IDE step, so the product can store, version and deploy the package but not build it. Search excerpts give 12346 as the default eServer/eRemote port, separate from the project upload/download port. No unattended project upload was found.

- Kanıt: üretici belgesi ([kaynak](https://www.deltaww.com/en-US/service-support/faq/2523))
- Denetim: kritik, ayrıca doğrulanmadı

### 28. DVP programs can be copied inside the PLC to flash as protection against battery loss

ISPSoft offers a permanent backup from PLC memory to internal flash and back, covering the program and D registers (D2000-D11999), because SRAM content is lost with the battery. It is an interactive ISPSoft function that protects one device. It does not provide an external copy.

- Kanıt: üretici belgesi ([kaynak](https://www.deltaww.com/en-US/service-support/faq/1911))
- Denetim: ayrıca doğrulanmadı

### 29. libfins already implements the FINS program, parameter and file commands under MIT, but is now archived

C library by lammertb, 135 stars, archived 2026-12-26. The header declares CPU data/status read, connection data read, parameter and program area read/write, file name read, file read/write, area-to-file transfer and compare, access log and error log reads, over UDP and TCP. Good base to fork or port, with the write functions compiled out of the monitoring build. The write access log appears only as a clear function in the part of the header seen.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/lammertb/libfins/HEAD/include/fins.h))
- Denetim: kritik, ayrıca doğrulanmadı

### 30. omron_fins (Python) reads programs to file, but its restore routine should not be used

PyPI package fins 1.0.5 (2025-08-21), GPL-2.0, 15 stars. plc_program_to_file loops on 0306. Reading the code, file_to_plc_program counts write cycles with a 992-byte block but sends 400-byte blocks by default, so larger programs would be written incompletely. It also switches the PLC to PROGRAM and back to RUN by itself. The licence also limits linking into a permissively licensed product.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/aphyt/omron_fins/HEAD/fins/fins_common.py))
- Denetim: ayrıca doğrulanmadı

### 31. Apache PLC4X 1.0.0 has SLMP, Modbus and EtherNet/IP drivers but no FINS driver

Java first, Apache-2.0, 1.0.0 released 2026-09-07, 1818 stars, active in December 2026. The driver folder includes slmp, modbus, eip, s7, opcua, ads and umas. It was not checked whether the SLMP driver covers 0101 or file commands.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://api.github.com/repos/apache/plc4x/contents/plc4j/drivers))
- Denetim: ayrıca doğrulanmadı

### 32. No library was found for the SLMP file commands; other protocol libraries are available

pymcprotocol (Python, MIT, 0.3.0 from 2021, 108 stars) has read_cputype, device access and remote control but no 18xx commands. Others: pymodbus 3.17.0 (Python, BSD-3, 2026-12-23), libplctag (C, MPL-2.0, active), pycomm3 (Python, MIT, last push 2025-12), cpppo 6.1.0 (Python, 2026-12-22), aphyt 0.1.30 (Python, GPL-2.0, 2026-09-09, NJ/NX variables), gofins (Go, MIT, 2019), xiaotushaoxia/fins (Go, MIT, 2024-10). HslCommunication (C#) needs a paid activation code: avoid.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/senrust/pymcprotocol/HEAD/src/pymcprotocol/type3e.py))
- Denetim: kritik, ayrıca doğrulanmadı

### 33. Readable offline diffs of GX Works3 and Sysmac Studio projects are now possible with permissive tools

gx3-cli-mcp: Python, Apache-2.0, 0.4.1 (2026-12-21), 12 stars, reads .gx3, offers diff and semantic-diff and SVG ladder export, and does not decrypt encrypted projects. For .smc2, all MIT: ebalvis/ExtractSysmac (Pascal, 2026-07), smc2kit, open-smc2 (0.12.2, semantic diff) and smc2-ladder-parser. The last three were created in December 2026 with 0-1 stars, so treat them as experimental. No parser for Delta project files or CX-Programmer files was found.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/purinzan/gx3-cli-mcp))
- Denetim: kritik, ayrıca doğrulanmadı

### 34. Commercial backup products drive the vendor IDEs instead of a published API

Search excerpts of octoplant/versiondog documentation say the matching MELSOFT editor must be installed on the agent computer, and that CX-Programmer uploads need the agent to run as an application in a logged-in, unlocked session. That points to user-interface automation. The pages have moved behind a login and could not be opened. No documented command line was found for CX-One, Sysmac Studio, ISPSoft, DIADesigner or DIAScreen.

- Kanıt: topluluk
- Denetim: kritik, ayrıca doğrulanmadı

## Öneriler

- Build native SLMP file reading (1810, 1827, 1828, 182A) as the main Mitsubishi Q/L/iQ-R backup path. Poll the directory listing often and pull files only when date, time or size changes. Keep Q FTP as a fallback.
- For FX5, do not promise direct program pull. Offer GOT backup pickup, SD card files, and import of the .gx3 project from an engineering folder.
- Build a native FINS driver covering 0501, 0502, 0601, 0201, 0306, 2201, 2202 and 2140. Port from libfins (MIT) and store one hash per block so changes can be located.
- For NJ/NX, prototype _Card1BkupCmd plus FTP pickup on a real controller before committing to it. Until proven, support FTP pickup of backups started by the operator or by the PLC program.
- For Delta DVP and AS, scope the first release to Modbus status, inventory and versioned import of ISPSoft, DIADesigner and DIAScreen files. State this limit openly in the device library.
- Separate read-only and write command allow-lists in code. Monitoring must be unable to send SLMP 1001-1006, 1617, 1820-1826 or 1829, FINS 0202, 0307, 0401, 0402, 2203 or 220A-220C, or any Delta M1072 write.
- Treat backup triggers that write to a controller or its card (iQ-R SM1351, FINS 220B/220C, NJ/NX ExecBkup) as operator-approved actions with an audit entry.
- Commit the untouched vendor files to git together with a manifest (model, firmware, file dates, hashes, source route). Add readable exports from gx3-cli-mcp or an .smc2 parser as a derived view, never as the restore source.
- Treat GX Works3 Open Interface upload as an optional experimental plug-in that runs against the user's own licensed installation. It is undocumented and could change with any GX Works3 update.
- Return a clear protected status whenever a device refuses access because of a password, read protection or security setting, and stop there.
- FTP and these protocols are unencrypted and mostly unauthenticated. Keep credentials in a local vault, warn on factory default logins, and recommend an isolated OT network.
- Prefer MIT, BSD, Apache-2.0 or MPL-2.0 libraries. Avoid HslCommunication, and avoid linking the GPL-2.0 aphyt packages unless the product itself uses a compatible licence. Check the Nmap licence before bundling its FINS script.
- Add GOT3000 (GT37) and MELSEC MX Controller (MX-R, MX-F) to the device catalogue and drawing library.

## Açık sorular

- Which iQ-R file types can be reached by SLMP and FTP? The table is in the iQ-R CPU manual SH-082488ENG, which was too large to open.
- Can iQ-R SM1351 be set over SLMP, and what are the exact backup folder layout and firmware limits?
- Can _Card1BkupCmd.ExecBkup on NJ/NX be written from outside over CIP or FINS, and from which unit version? Manuals W501 and W506 were not opened.
- Do GX Works3 Upload, UploadProject and Download work against a real PLC, and does Mitsubishi permit this use? No published test was found.
- Which CS/CJ/CP words hold the last program and parameter overwrite dates? A090-A097 appeared only in search excerpts and CJ2 is unconfirmed (W473).
- Which Delta AS registers give model, firmware and current error, is SM215 read-only, and which flags trigger the .dup SD backup?
- Is there any Delta DVP register that identifies the exact model?
- Do AS300 and DVP-SE CPUs answer the UDP 20006 discovery broadcast?
- What folder and file names does GOT backup use, and does the GOT FTP server expose that folder?
- Which files does the DOP-100 FTP server expose, and can projects be uploaded through it?
- Do CX-One, Sysmac Studio, ISPSoft, DIADesigner or DIAScreen have any supported command line? None was found, which does not prove none exists.
- The Mitsubishi RUN-state and error registers, and the Delta DVP Modbus base addresses, need checking against vendor tables and hardware.
- Coverage limits: several vendor manuals over 10 MB and some blocked sites could not be read, and no device was contacted. The fetch tool automatically cached some vendor PDFs in the session's own tool-results folder; nothing was written to the project.
