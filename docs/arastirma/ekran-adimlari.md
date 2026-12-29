# Opening the screen of panels: open points

The steps themselves live in `library/*.json` under `screen`, each with its source. This page keeps what the
research and its check could not settle. Nothing here was tried on a real panel.

## siemens

- CHANGED unified-basic, unified-comfort: the claim that only User1 can be given control was wrong. User1 and User2 each have their own control option, both off at first.
- CHANGED basic-panels-2: the claim that the server does not start by itself after a restart was wrong. Without the automatic start option it starts later, together with the project. The project steps now cite the Basic Panels manual, because the TIA help page names only Panels, Comfort Panels and RT Advanced.
- CHANGED basic-panels-1: the argument based on the TIA help list of suitable devices was removed. That list also leaves out the second generation, which does have Sm@rtServer. The result (no function found) rests on the 04/2012 manual and the V20 technical data, neither of which mentions Sm@rtServer. No Siemens document was found that denies it outright, so it stays unverified.
- CHANGED mp-277, mp-377: the claim that at most two of the options ProAgent, Sm@rtAccess and Sm@rtService can run together was a misreading. The catalogue says all three can run together, but then at most 2 clients can connect.
- CHANGED mobile-panels-2: the claim that F models refuse empty passwords was not found in the manual or the help and was removed.
- CHANGED all Sm@rtServer families: a password longer than 8 characters is not simply cut. The 2020 research paper found that most normal VNC clients then fail to connect. That a client without encryption support cannot connect while "Encrypt communication" is on is now stated as fact, with the TIA V20 help as source.
- CHANGED comfort, comfort-outdoor, comfort-pro client limits: in the TIA V20 table the 15 inch column says 3 clients, while the Siemens migration guide of 09/2024 says 2 for 15 to 19 inch. Both are given. The page text does not label its five columns; they were matched to panel sizes through the tag and screen counts in the same table, which fit the Comfort manual and the migration guide.
- CHANGED WinCC flexible families (177, 270, 277, MP 277, MP 377): the steps now cite Siemens example 49368600, where the tab, button and option names can be read. The project option label "Sm@rtAccess or Service: Start up Sm@rtServer" was read in a screenshot of that example and in the Siemens licence key list (there written SmartServer).
- NOTE WinCC flexible families: example 49368600 itself switches "Start automatically after booting" off, because it starts the server on request. The advice to switch it on comes from the WinCC flexible 2005 Getting Started (OP 270).
- CHANGED logo-9: the missing wizard step "Trust CA settings" was added. CHANGED logo-8: the Turkish note wrongly spoke of newer LOGO!Soft Comfort versions and now matches the English text. CHANGED unified-comfort: the licence text now cites the migration guide.
- CONFIRMED panels-177: the TP 177B 4 inch is listed as a new device, with both options, in the Siemens document on WinCC flexible 2008.
- OPEN max_clients is null for comfort, comfort-outdoor, comfort-pro, mp-377 and panels-270, because it depends on the screen size; the figures are in the notes.
- OPEN Siemens sources disagree on three more points: Basic 2nd generation licence (panel manual: needed until V17; migration guide: up to V14), Mobile Panels licence-free from V14.1 or V15.1, and whether Sm@rtServer on Comfort Panels without automatic start must be started by hand or starts with Runtime.
- OPEN the default state of "Encrypt communication" on Comfort and Mobile Panels was not found in a Siemens document. The 2020 paper says it is off until activated.
- OPEN panels-177, mp-277, mp-377: the steps were read for the TP 277 and OP 270, not for these exact models. Their own manuals only confirm the Control Panel button and that extra tabs depend on the project options; the MP 377 manual was not read.
- OPEN mobile-panels-2: the manual used is a 09/2018 copy on a distributor site. A newer edition (07/2024) was not checked.
- OPEN comfort-pro: only the Chinese manual was found. It refers to the Comfort Panels manual. The PRO models are not named in SSA-538778 and no client limit of their own was found.
- OPEN unified-basic: the project steps stay unverified, because the V21 help page names only Unified Comfort, although the Unified Basic manual says the Smart Server can also be enabled in the runtime settings. No licence statement was found. The OTCenter library lists this family without VNC; that should be reviewed for V21.
- OPEN unified-basic, unified-comfort: no text was found on whether the Smart Server setting survives a restart of the panel.
- OPEN ipc477e: Siemens documents describe WinCC Runtime Advanced on a PC and do not name the IPC477E, so the family stays unverified. The firewall hint is general advice without a source. Other software on the PC, such as WinCC Unified or Runtime Professional, was not covered.
- OPEN WinCC flexible panels: no Siemens security advisory for their Sm@rtServer was found, so the notes only say that no update was found.
- OPEN logo-8: the port is null. Siemens documents mention 8080 only for remote access, forum posts and third-party pages contradict each other, and the LOGO!Soft Comfort V8.4 help PDF was too large to open.
- OPEN logo-9: the system manual could not be opened. How the settings reach the device, the default state of the web server and the number of browsers allowed are not confirmed.
- OPEN Siemens forum pages returned an access error (403), so forum statements were not used as evidence. Nothing here was tested on a real device.

## weintek-fatek-abb-delta

- Nothing was tried on a real device. 'documented' means I read the steps in a vendor document or a copy of it; several copies are hosted by distributors.
- CHANGED weintek.cmt: removed the claim that plain cMT panels get the renamed 'VNC' / 'Enable' page from OS 20231201. Weintek states this only for the cMT X Series; only Maple Systems suggests it for cMT.
- CHANGED weintek.cmt-headless: now documented. The cMT Viewer steps and the limit of 1 to 10 viewers were read in the cMT-SVR manual. Weintek's Appendix A gives a VNC server to the cMT-FHD, but not to the cMT-SVR or cMT-G01, and says cMT Viewer does not support the cMT-G01. The port 10763 and the limit 10 apply to the cMT-SVR only; the cMT-FHD uses VNC on 5900.
- CHANGED Weintek (EasyBuilder Pro families): Appendix A could be read after all and is now a source. The 8 character limit is my conclusion from LW-9530 having 4 words; the manual does not state a length rule.
- CHANGED weintek.mt8000-i: I read the EasyBuilder8000 manual, including the dialog pictures. The project route now uses 'System Parameter Settings' > 'System Setting' > 'VNC server' > 'Password from project' instead of an input object on LW-9530. In that manual LW-9530 has 8 words, so the 8 character conclusion does not apply here.
- CHANGED fatek.p5: the Download Manager steps were corrected to 'Download Current Project' > 'Write System Setting' > 'Edit' > 'System Setting Configure'. The remark that older versions call the block 'Server' was removed because I did not find it.
- CHANGED ABB CP600 families: the edit button is now a fixed step; system passwords work for VNC only with 'Encryption' on; added the USB keyboard remark and the ABB advisory 3ADR010377 (fixed in PB610 2.8.0.424 and BSP V2.31). The ABB file of the PB610 2.08 manual was too large for my tool, so I read the same revision at ecdcontrols.com and set it as the step source.
- CHANGED delta.dop-103/107/110/112: the DIAScreen steps, port 5900, default password and 64 connections were confirmed in the manual text and its dialog picture. The on-panel steps were adjusted to Delta FAQ 2239 but stay unverified. For the DOP-112/115 'Network Use' is now a step. The licence text now names the data package DX-TRA-9912 for wireless access (not for the DOP-112/115, whose wireless module is not supported).
- CHANGED delta.dop-300s: the second data package was added, and the remark that cloud templates also switch on VNC. The earlier wording 'through Delta's cloud' was removed because the catalogue table does not say it.
- OPEN Weintek: the default VNC password 111111 comes only from Maple Systems, which sells the panels under its own name. Weintek documents 111111 only for the system password.
- OPEN Weintek: the manual does not say whether VNC stays on after a restart. Maple Systems uses a 'Set Bit' object with 'Set ON' for LB-12092 on the Common Window so that it is on after every start.
- OPEN Weintek: the cMT3218XP, cMT3072XH3 and MT8072iP are not in Appendix A, so VNC is taken from the series and not from their own row. No VNC tab on the iP panel itself was confirmed.
- OPEN Weintek: CVE-2024-55025 was seen only in vulnerability database summaries, not in a vendor advisory. No fixed version was found. The 2024 edition of the EasyWeb manual could not be opened; the 2020 edition was used.
- OPEN fatek.p5: the manual states no default port (5900 is only an example), no maximum number of clients per model, no password length and no default password.
- OPEN ABB: whether 'Encryption' is on by default in current firmware is known only from the Exor JMobile manual, not from ABB. The PB610 4.05 manual could not be opened.
- OPEN abb.cp400: only the CP405/CP408 manual was opened. The manuals of the CP410M, CP415M, CP420B, CP430, CP435T, CP440C-ETH and CP450T were not found or not opened, so 'none' is not proven for them.
- OPEN Delta DOP-100: the on-panel VNC steps and the DOPSoft 4 steps come from integrators only. Delta's own manual confirms the page 'System Setting' > 'Network App' on the panel, but only for SMTP and FTP.
- OPEN Delta: the DIAScreen manual gives 5900 as the default port and in a note asks for 5902 with VNC Viewer. The effect of 'Enable TLS security protocol' is shown in the dialog but not explained, and was not tested.
- OPEN delta.dop-107h: the catalogue does not list VNC for the handheld. OPEN delta.dop-100l: VNC is in the 2026 catalogue, but no manual with steps for the L series was found.
- OPEN delta.dop-b: the eRemote manual could not be opened (Scribd shows only the first part, deltronics.ru answered with an error). No steps, port or password are known; the model list comes from a search excerpt.
- OPEN delta.dop-a and delta.tp: no document was found. The statement that TP panels have no network port comes from the library entry only.
- OPEN licences: no source says that VNC on the local network needs a licence, and no source says that it does not. The texts were left empty or say so.
- SUGGESTION: some entries in library/*.json may need an update after review: delta.dop-300s, delta.dop-100l, abb.cp600-eco, abb.cp600-pro and weintek.cmt-headless. The library holds only a placeholder model for the DOP-100L; the catalogue names DOP-107L1/L2 and DOP-110L1/L2. I changed no project file.
- METHOD: the DIAScreen manual (14 MB) and the EasyBuilder8000 manual (18 MB) exceeded the web tool's limit, so I fetched them from the listed addresses with a small script that read them in memory. Smaller PDF files were saved by the web tool in its own results folder. Text extracts and a few dialog pictures are in the session scratchpad folder verify-wfad and can be deleted.

## mitsubishi-omron

- CHANGED mitsubishi.got3000: with "Connect using SSH port forwarding" ticked, the manual (SH-082590ENG-A, 74.2.7) allows only SSH connections; it must be cleared for plain VNC. The manual's example has it ticked. A detection that finds port 5900 closed on a GOT3000 may therefore mean SSH-only, not VNC off.
- CHANGED mitsubishi.got3000: setup now points to the Screen Design Manual SH-082590ENG-A chapter 74; trial rule and activation file request added; the licence suffix "-1 or -5" removed because I could not confirm it.
- CHANGED mitsubishi.got2000 and got-simple: trial wording corrected (30 minutes per connection, power cycle between trials, 30 trials in total). Password rule added (up to 31 characters, only the first 8 are checked). 5900 is now called the manual's example, not a default; the text gives only the range 1024 to 65534.
- CHANGED mitsubishi.got2000 and got-simple: bit GS1792.b0 added. When it is 1 the panel refuses VNC clients although VNC is switched on, which matters for the detection.
- CHANGED mitsubishi.got2000: the panel licence steps now come from the utility manual SH-081195ENG-AQ, which confirms the "Regist" button. mitsubishi.got-simple: separate licence steps for GS25 added from the same manual, because its part 1 covers GS25.
- CHANGED omron.nt: raised from unverified to documented after reading copies of V062-E1-02 (NT31C) and V063-E1-03 (NT631C). The NT11 and NT21 manuals could not be opened.
- CHANGED omron.nb: VNC works only in landscape layout. omron.ns: Japanese system language condition and the vendor manual V083 added. omron.na: default corner added. omron.ny: manual W568 added.
- PROJECT DATA: library/mitsubishi.json gives GT SoftGOT2000 the screen method vnc. Its own manual and the function lists say it is not supported, so the entry should be corrected. I did not change any project file.
- OPEN: Mitsubishi pages contradict each other. A US marketing page lists GT23 and SoftGOT as supported, and the remote solutions page names GT SoftGOT3000 for VNC; the manuals show GT23, SoftGOT2000 and SoftGOT3000 as not supported. I followed the manuals.
- OPEN mitsubishi.got1000: port and password fields not read (they are in SH-080867ENG, which I could not open). Support on GT15, GT12, GT11 and GT10 is not confirmed. The licence menu was read only for GT14, not for GT16. Whether trial use exists is not known.
- OPEN mitsubishi.got2000: the panel licence menu for GT2107-W was not read. The security notice does not name GS25, so its status for CVE-2021-20590 is unknown.
- OPEN mitsubishi.got3000: password length and characters were not read. The exact write menu name was not read, so the step says only to write the package data.
- OPEN omron.nb: no document states the port. The client limit disagrees: the NB-Designer manual says four, the practice guides say there is no restriction. The menu name for the download was not read.
- OPEN omron.na: no document gives a number for the client limit.
- OPEN omron.ns: the "FTP/Web" step was read only in a third-party copy of V100. The vendor manual V083 confirms the System Menu, the Comm tab, Ethernet and Write, but does not mention the web interface. The update warning in the Omron article is about the FTP setting; that it also applies to "FTP/Web" is an inference.
- OPEN omron.ny: the statement rests on the absence of VNC in two manuals, not on a sentence that rules it out.
- OPEN omron.nv: NV4W-MG21 is in the library but not in the brochure.
- OPEN for all families: no source says whether the VNC setting survives a restart or a project download from another computer. No step was tried on a real device.
- SIDE EFFECTS: I wrote a file lib.mjs in the shared scratchpad folder without checking whether another agent already had one there. I used two existing browser tabs to read manuals and set them back to their earlier addresses.

## rockwell-schneider-ls-pc

- GENERAL: Everything was checked by reading only. No step was tried on a real panel or PC. No project file was changed.
- CHANGED rockwell.panelview-plus-7: The Windows CE steps are now documented. They were read in 2711P-UM008B on Rockwell's own server and in a copy of 2711P-UM007D.
- CHANGED rockwell.panelview-plus-7: New entry for Performance Series B (Windows 10 IoT), read in a copy of 2711P-UM008I. Release notes 12.104 and 12.105 show that VNC exists only from firmware 12.105.
- CHANGED rockwell.panelview-5000: The panel steps are now documented with the exact option names (2713P-UM001D and 2715P-UM001). max_clients 1 comes from two Rockwell release notes.
- CHANGED rockwell.panelview-800: The firmware and series limits for VNC were confirmed in a Rockwell release note.
- CHANGED schneider.harmony-gtux: Raised to documented, because the 2023 GTUX catalogue confirms Web Gate on panels with an Ethernet port. The page with the steps does not name the GTUX.
- CHANGED schneider Web Gate families: Added a step to check Data Sharing and its port number.
- CHANGED schneider Web Viewer families: Removed FAQ000159682, which returns 404. Added FAQ000219759 and the March 2021 ST6 catalogue as licence sources.
- CHANGED ls.xp, ls.exp, ls.ixp: Port set to 5900. This is a conclusion from two vendor sources: the VNC Viewer window in the XP-Builder manual shows 5900 preset, and the LS support page connects an ordinary VNC app by IP address only. The XP-VNC server manual itself never states the port. Set it back to null if a direct statement is required.
- CHANGED ls.xp, ls.exp, ls.ixp: The LS support page of May 2025 shows that an ordinary VNC Viewer app can connect and that only one client is accepted. The draft had left this open.
- CHANGED ls.xp, ls.exp, ls.ixp: The password is now set before the server is started. The panel is now added as a node first. Warnings were added that the panel must be on its main screen and that XP-Remote locks local operation.
- CHANGED ls.xp and ls.exp: The models without Ethernet are now named: XP30-BTE, XP30-TTE, XP40-TTE, XP50-TTE, eXP30-TTE, eXP40-TTE, eXP2-0502 and eXP2-0702.
- CHANGED generic.hmi: Making a backup of the project is now the first step.
- LIBRARY CONFLICT: library/rockwell.json gives method none for the PanelView 800, but the manual describes a VNC server with one connection.
- LIBRARY CONFLICT: library/ls.json gives vendor_tool with 4 clients. The 4 clients belong to XP-Remote; XP-VNC accepts one.
- LIBRARY CONFLICT: library/ls.json lists Ethernet for eXP2-05xxD and eXP2-07xxD. The eXP2 manual says that eXP2-0502 and eXP2-0702 have none.
- LIBRARY GAP: The newer LS iXP3 is not in the library. Its manual describes a built-in VNC server under Control Panel > Remote Control with its own port and password. This is only mentioned in the note of ls.ixp.
- OPEN rockwell.panelview-standard: No document about remote screen access was found, so setup stays empty.
- OPEN rockwell.panelview-800 and rockwell.panelview-5000: No vendor document that could be opened states the port. The library uses 5900 for the PanelView 5000.
- OPEN rockwell.panelview-plus-6: The icon name Server Config was read in the PanelView Plus 7 manuals, not on the Plus 6 pages that were opened.
- OPEN rockwell.panelview-plus-6 and 7: Port 5900 comes from a distributor copy of a Rockwell technote.
- OPEN rockwell.panelview-plus-7: The number of clients was not found. For Series B the VNC password rules are missing, and it is unclear whether SSH is required. Ping is also off by default on Series B, so detection must not depend on ping.
- OPEN rockwell.panelview-5000: The project steps, the password rules and the reset to disabled after a restart come only from search excerpts, because the Rockwell pages return 403.
- OPEN schneider.harmony-st6, stm6, p6: The project menu names come from a search excerpt of the Pro-face BLUE help and are unverified. The Web Viewer port is not confirmed; 8082 is only the BLUE default for the web server.
- OPEN schneider Web Gate: Vendor pages contradict each other on HTTPS.
- OPEN schneider.harmony-p6 and the Open Box types of harmony-gtu: No Schneider statement was found on installing a VNC server. One integrator page says that Schneider does not support it, but that page is not reliable.
- OPEN ls families: The menu names come from an XP-Manager manual of 2010, which calls the same menu XP-VNC Server Management in one place. The LS support page and a Korean LS guide show the same functions by right-clicking the panel node. Whether a panel without a password accepts VNC connections was not found.
- OPEN licences: No licence statement was found for Rockwell and LS, so those texts are empty.
- OPEN generic.ipc: The TightVNC, Microsoft, UltraVNC and TigerVNC pages were opened again and agree with the steps. The last firewall step (switching off the TightVNC rule) follows from the MSI guide, not from the Microsoft page, and the name of that rule was not read. The systemd step and Wayland are not covered by the TigerVNC pages, so the Linux entry stays unverified.
- METHOD: Some PDFs above 10 MB were read as pages in the browser. Pages that return 403 were not opened by another route. Claims from them are marked as search excerpts.
