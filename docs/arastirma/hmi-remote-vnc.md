# Panel ekranına uzaktan erişim (VNC)

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

Most target panels do offer a standard RFB/VNC server, usually on TCP 5900, but it is off by default or must be enabled on the panel or in the project. Confirmed in vendor documents: Siemens Comfort, Basic (TIA V14+) and Unified Comfort; Weintek; Delta DOP-100; Mitsubishi GOT2000/GS21 (paid licence); Omron NA/NB; ABB CP600; FATEK P5. Rockwell is supported only by secondary copies. No native VNC server was found for Schneider Harmony/Magelis (Web Viewer/WebGate instead), Omron NS (browser Web Interface) or LS (XP-Remote, plus an add-on XP-VNC).

noVNC 1.7.0 (MPL-2.0) fits the client side and already contains a Siemens-specific handshake workaround. Browsers cannot open raw TCP, so a server-side gateway is mandatory. noVNC's view-only switch is client-side only, so the gateway must enforce view-only, hold the VNC password, and record and audit sessions. VNC authentication is weak, uses at most 8 characters and has no encryption.

For PCs, use VNC through the same gateway, and RDP through IronRDP or optional Guacamole.

Many Rockwell, Delta and Schneider pages refused automated access. Claims seen only in search excerpts are marked "inferred". No device, simulator or handshake was tested.

## Bulgular

### 1. Siemens Unified Comfort Panels have a built-in SmartServer that accepts ordinary VNC clients on TCP 5900.

Source: V19 operating instructions (11/2023). Set in Control Panel > Network and Internet > Smart Server; off by default. It can only be enabled after two different user passwords are set. Each password must be EXACTLY 8 characters with upper case, lower case, digit and special character. Each user has its own 'allowed to remote control the panel' option, off by default, so view-only is the default. Port is 5900 (automatic) or set manually. 'Secure communication via self-signed certificate' is ON by default; only clients with SSL support can then connect, and it must be cleared for Siemens' own SmartClient application. The manual names TigerVNC as an example client. Several clients can share one password; Siemens recommends at most 3. The mobile SmartClient app does not work. The licence need is not stated in this section.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/164/109826164/att_1161674/v1/HWUnifiedComfortPanelsenUS_en-US.pdf))
- Denetim: doğrulandı. Panel manual pp. 101-103: off by default, port 5900, two different 8-character passwords, remote control right off by default, TigerVNC named, 3 clients recommended as the maximum. A separate Siemens repository also uses port 5900 and the TLS option. The manual section does not state a licence requirement.

### 2. A Siemens-hosted noVNC-based app connects to Unified Comfort SmartServer only when TLS is switched off.

The Industrial Edge 'VNC Client for Unified Panels' repository (GPL-3.0, core is noVNC) states default port 5900, configurable, and requires the self-signed-certificate option to be unticked because encrypted connections are unsupported. It also says that since TIA Portal V21 a Smart Client is built into the panels, so the app is kept as backup only and gets no updates or security patches. This shows noVNC works against Unified Comfort, but unencrypted on the panel leg.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/SiemensIndustryPL/-EDGE-VNC-Client-for-Unified-Panels))
- Denetim: doğrulandı. Repository opened: GPL-3.0 with an MPL-2.0 noVNC core, encryption unsupported, port 5900. It says it is superseded by the built-in Smart Client from V21 and gets no further updates. Useful as a reference, not as a dependency. Same source as the claim; no second source was found.

### 3. Siemens Comfort Panels allow up to three simultaneous Sm@rtClients, and SIMATIC IPCs up to four, depending on panel and settings.

Siemens remote-access overview for Comfort Panels (V16, 2020). Clients can be the Sm@rtClient app, the Windows viewer, another panel or a browser. Remote actions are visible on the local screen, so a person on site can follow them. SSA-538778 separately confirms port 5900/tcp for SmartVNC. The older browser route uses port 5800 (Java) and is not usable in modern browsers.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/153/109476153/att_1016756/v3/109476153_Remote_Panels_General_V16_DOC_en.pdf))
- Denetim: doğrulandı. V16 overview p. 7: up to three clients per Comfort Panel and four per IPC. A separate Siemens advisory (SSA-538778) confirms TCP 5900 and lists critical SmartVNC flaws (CVSS up to 9.8), fixed in V15.1 Update 6 and V16 Update 4, so the product should warn about older panels. Port 5800/Java was not found in the document and stays unverified.

### 4. Sm@rtServer is available on SIMATIC Basic Panels from TIA Portal V14; the PC runtime (WinCC RT Advanced) needs no licence from V14 SP1.

Stated in the Siemens RT Advanced application note (2018), which also describes Password 1 and Password 2, each with its own 'View only' box, and a warning not to keep default passwords. The monitoring tool Sm@rtServiceMonitor does not work with Basic Panels. An integrator page (dmcinfo.com) says Comfort Panels need no separate licence from V14. Search excerpts say Basic Panels still need a per-panel licence; I could not open a Siemens page for that. The exact Basic Panel generation, client limit and order number remain unknown.

- Kanıt: üretici belgesi ([kaynak](https://cache.industry.siemens.com/dl/files/153/109476153/att_959406/v1/109476153_Remote_Panels_RTAdv_DOC_en.pdf))
- Denetim: kısmen doğru. Basic Panel support from V14 and licence-free RT Advanced from V14 SP1 are confirmed. Licence detail is outdated: a search excerpt of the Siemens catalogue lists the Basic Panel licence (6AV2107-0CR00-0BB0) for V14-V16 and says the function is integrated from V17. The Basic Panel client limit remains unknown.

### 5. Unified Basic Panels appear to have gained a SmartServer only with WinCC Unified V21.

A release-tracking page (update dated 14 Jan 2026) lists 'Smart Server for Unified Basic Panels' and 'Smart Client App for Unified Comfort Panel' as V21 items. It gives no port, licence or encryption details. Treat Unified Basic below V21 as having no screen access until a Siemens source confirms otherwise.

- Kanıt: topluluk ([kaynak](https://devicebase.net/en/siemens-wincc-unified/updates/smart-client-app-for-unified-comfort-panel/8i2))
- Denetim: ayrıca doğrulanmadı

### 6. Siemens panels use a TightVNC-derived handshake with a vendor quirk, and noVNC already handles it.

noVNC v1.7.0 core/rfb.js, _negotiateTightTunnels: some Siemens panels offer security type 16 (Tight) and list only proprietary tunnels (vendor SICR, signature SCHANNEL) without NOTUNNEL. noVNC detects this and proceeds with tunnel 0. The fix dates from June 2018 (issue 1030, Windows CE 6 panels, server version 003.008). Any self-written gateway that performs the RFB handshake must copy this behaviour. A 2020 research paper on the panels (arXiv 2009.03961) also reports standard VNC authentication for third-party clients, an 8-character limit there, and unencrypted third-party sessions.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/novnc/noVNC/v1.7.0/core/rfb.js))
- Denetim: doğrulandı. noVNC v1.7.0 source contains the special case for the Siemens server signature. An academic paper independently confirms ordinary VNC clients work with these panels and describes a brute-force weakness (CVE-2020-15786). The 8-character limit, lack of encryption and the 2018 issue number were not seen in what was opened.

### 7. Older Siemens panel firmware has known SmartVNC vulnerabilities, so firmware level belongs in the health check.

SSA-538778 (CVSS up to 9.8, including remote code execution and denial of service): Comfort, Comfort Outdoor, KTP Mobile and WinCC RT Advanced are fixed in V15.1 Update 6 and V16 Update 4; Siemens' mitigation is to restrict 5900/tcp to trusted IPs. SSA-542525: missing brute-force protection fixed in V16 Update 3 (Basic 2nd gen, Comfort, Mobile) and V16 Update 5 (Unified Comfort). Siemens states password truncation to 8 characters cannot be fixed because it follows from the RFB standard.

- Kanıt: üretici belgesi ([kaynak](https://cert-portal.siemens.com/productcert/pdf/ssa-538778.pdf))
- Denetim: ayrıca doğrulanmadı

### 8. Weintek HMIs include a VNC server with optional password, single or multiple connections and, on newer models, an interlock.

EasyBuilder Pro V6.10.01 manual, chapter 4 (copy on a distributor site). Newer models: System Settings > VNC with Enable, Multiple Connection, Require Password and VNC Interlock (idle timeout, status bar). Older models: 'VNC server setting' with single- or multi-connection start. Chapter 5 (Remote tab) adds 'Password free', 'Monitor mode' (view-only) and 'Password from project'. No licence is mentioned, and the manual warns that more clients slow HMI communication.

- Kanıt: üretici belgesi ([kaynak](https://www.rusavtomatika.com/upload_files/documents/weintek/EBPro/UserManual/eng/UserManual_separate_chapter/Chapter_04_Hardware_Settings.pdf))
- Denetim: doğrulandı. An independent vendor article on the same cMT/EasyBuilder settings confirms enable, password requirement, multiple connections, and the VNC interlock from OS 20231201, plus password-free, monitor-only and project-password modes. Port, licence and default password are not stated there. The product should flag panels in password-free mode.

### 9. Weintek-built panels use VNC port 5900 and expose system tags that show and control VNC state.

Technical note 5050 from Maple Systems (sells Weintek-type HMIs): LB-12088 monitor mode only, LB-12089 no password, LB-12090 client connected, LB-12091 disable auto-logout, LB-12092 VNC server on/off (the only way on older cMT without a settings page), LB-12093 single/multi, LW-9530 (8 words) password. Default VNC password 111111, so flag it as a finding. A companion port list gives 5900 for VNC, 5800 for WebView on cMT X, 10763 for cMT Viewer, 8000 for HMI communication and 20248 (older series) for project download.

- Kanıt: topluluk ([kaynak](https://maplesystems.com/?p=46666))
- Denetim: kritik, ayrıca doğrulanmadı

### 10. Weintek cMT X also has a built-in browser view (WebView) as an alternative to VNC.

Easyweb 2.0 manual UM020001E (Aug 2024): enable WebView in Easyweb, optional password, optional Force HTTPS, up to 4 users at once, path /app/dashboard, supported in Edge, Chrome and Firefox. The option 'same HTTP port as EasyWeb' makes it use port 80. It is useful as an 'open web view' link when VNC is disabled.

- Kanıt: üretici belgesi ([kaynak](https://www.rusavtomatika.com/upload_files/documents/weintek/Document/UM0/cMT-X-Series-Easyweb-2.0-UserManual-eng.pdf))
- Denetim: ayrıca doğrulanmadı

### 11. Delta DOP-100 has a built-in VNC server, and a lock function that downgrades remote users to monitoring while someone operates locally.

Delta DOP-100 catalogue (copy on RS): works with ordinary VNC client apps on Windows, iOS and Android. With the lock function on, remote viewing continues but remote operation is blocked. The catalogue marks VNC as available only on certain panel types, so support must be stored per model in the device library. It also lists a separate web page for register monitoring. The page does not give the port, client limit or security type.

- Kanıt: üretici belgesi ([kaynak](https://assets.rs-online.com/v1695390379/Datasheets/ef456d47ccf0267a97630ef6c2978199.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 12. Delta DOP VNC probably defaults to port 5900 with the well-known password 12345678, set in DOPSoft.

Seen only in search excerpts of Delta's DOP-W VNC guide and DOPSoft manual; the pages returned errors or required accepting Delta's download terms. Excerpts give: Options > Configuration > Network App > LocalHost > Net App VNC; example address on 5900; port changeable; browser viewer on 5800; a system control flag that makes VNC monitor-only. DOP-100 may differ from DOP-W. Nothing was found for DOP-300.

- Kanıt: çıkarım
- Denetim: kritik, ayrıca doğrulanmadı

### 13. Mitsubishi GOT2000 VNC needs a paid licence per function and allows only one client per GOT at a time.

Mitsubishi page: supported on GT27, GT25, GT23, GS21, GT2107-W (only GT21 model listed) and SoftGOT. Separate licence GT25-VNCSKEY is required; a Mitsubishi FAQ confirms this and excerpts say GOT1000 licences do not carry over. Passwords can restrict monitoring and operation, and authorisation is exclusive to prevent simultaneous control. Enabled in GT Designer3 (common settings > VNC server). The page does not state the port or security type. The one-client limit means a background thumbnail job could block a real user, so sessions must be queued.

- Kanıt: üretici belgesi ([kaynak](https://us.mitsubishielectric.com/fa/en/products/hmi/human-machine-interface/got2000/got-solutions/remote/vnc-server))
- Denetim: kritik, ayrıca doğrulanmadı

### 14. Omron NA and NB both include a VNC server; NA defaults to port 5900 with a selectable View Only mode.

Omron HMI Remote Viewer guide V430-E1-02 (2018). NA: Sysmac Studio HMI Settings or the panel's Device System Menu > Interface Settings > VNC; port 5900 default; mode 'View Only' or 'View and Operate'; mandatory password of 5 to 8 alphanumeric characters. NB: NB-Designer > PT tab > Enable VNC; separate NUMERIC passwords (0 to 4294967295) for monitor and operation; leading zeros are dropped, so 001234 must be typed as 1234; identical passwords give operation mode; 'Enable Multi Access' allows several clients with no fixed limit. The NB port is not given in the section read. An Omron EU article says NA VNC is disabled by default for security reasons.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/v430_hmi_remote_viewer_practice_guide_en.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 15. No VNC server was found for Omron NS; it offers a browser-based Web Interface and FTP instead.

The NS-series brochure lists 'FTP Function and Web Interface' and says full screens can be monitored and operated. A search excerpt of manual V100 names Internet Explorer 6 and 7 as supported browsers, so it will probably not work in current browsers. Treat NS as 'external web link, legacy' with no embedded view. Its port was not found.

- Kanıt: üretici belgesi ([kaynak](https://docs.rs-online.com/13cb/A700000007477429.pdf))
- Denetim: ayrıca doğrulanmadı

### 16. Schneider Harmony on Operator Terminal Expert uses a browser Web Viewer, not a documented VNC server.

Schneider FAQ for v3.3 and later: maximum 3 simultaneous Web Viewer sessions on HMIST6/HMISTM6 and 5 on iPC runtime. Configuration is under System > Data Access (Remote Operation). An excerpt from a v3.2 FAQ also gives 5 for GTU. No official port was found; one community post suggests 8082. I found no Schneider document describing a native VNC server, but that is absence of evidence, not proof.

- Kanıt: üretici belgesi ([kaynak](https://www.se.com/uk/en/faqs/FAQ000256777/))
- Denetim: kritik, ayrıca doğrulanmadı

### 17. Older Schneider Magelis (Vijeo Designer) panels use WebGate, a proprietary data-sharing protocol, on ports 80 and 6000.

Schneider FAQ FA192486: 80 for HTTP and 6000 for data sharing (configurable 1 to 65535). FAQ000279471: up to 8 concurrent sessions, using VijeoViewer from v6.3 and Edge or Internet Explorer before. FAQ FA348469 separately says 13777 and 6001 must be open for VPN access to Magelis but does not say what each does. It cannot be embedded with noVNC; offer a launch link or the vendor viewer.

- Kanıt: üretici belgesi ([kaynak](https://www.se.com/ca/en/faqs/FA192486/))
- Denetim: ayrıca doğrulanmadı

### 18. Rockwell PanelView Plus 6/7 use VNC on 5900 (and 5800 over HTTP), both closed until enabled in the terminal's VNC Server applet.

Port table reproduced on a distributor site; Rockwell's own manuals returned HTTP 403. ViewPoint web access uses 80/443. Search excerpts of the PanelView Plus 7 Standard manual mention separate view-only and control passwords, and that default VNC settings give view-only access WITHOUT a password. Whether PanelView Plus 7 Performance Series B offers VNC is contradictory across sources, so mark it 'verify per catalogue number and firmware'.

- Kanıt: topluluk ([kaynak](https://servodynamics.com.vn/tcp-and-udp-ports-used-by-panelview-plus-6-and-panelview-plus-7-terminals/))
- Denetim: kritik, ayrıca doğrulanmadı

### 19. Rockwell PanelView 5000-series VNC appears to reset to Disabled after every reboot.

From search excerpts of Rockwell's View Designer v10 help (pages returned 403). Modes: disabled, view-only, full control. Each has its own 6 to 8 character password; a blank password disables that mode; identical passwords give view-only. A 'VNC closed' health result after a restart is therefore normal, not a fault.

- Kanıt: çıkarım
- Denetim: ayrıca doğrulanmadı

### 20. ABB CP600 (Windows CE generation, PB610) has a VNC server plugin on 5900/TCP, single client, with an empty password by default.

PB610 manual V1.91 (2015): add the VNC plugin in project properties and update the runtime, then open the dialog with the LaunchVNC macro to start/stop, set a password and enable autostart. More than one simultaneous client is not allowed. TightVNC is named as a compatible viewer. For the newer Linux generation, a Chinese manual contents list shows a 'start VNC server on Linux devices' chapter and a Secomea profile lists 5900, but I could not read ABB's own settings text.

- Kanıt: üretici belgesi ([kaynak](https://library.e.abb.com/public/14db91ea9daf49949714bd31d1d05bd5/3ADR059001M0206.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 21. LS iXP2 uses the proprietary XP-Remote tool; VNC seems to be an optional add-on called XP-VNC.

The iXP2 user manual documents an XP-Remote page: allow connection, maximum number of clients, idle timeout, control permission and connection password. It also mentions a VNC startup module among files stored on the panel. Catalogue excerpts say up to 4 PCs can use XP-Remote but only 1 can use XP-VNC, and that a web/VNC server package must first be installed with XP-Manager. No ports were found, and support on iXP2 versus eXP2 is unconfirmed.

- Kanıt: üretici belgesi ([kaynak](https://www.wolfautomation.com/content/lsis-xgt-ixp2-usermanual.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 22. FATEK P5 has a VNC Server function for operating the panel from a PC, tablet or phone.

Confirmed in a FATEK P5 HMI document hosted by a distributor, and in the P5 catalogue. Neither gives the port, password rules, client count, view-only option or licence. Assume 5900 only as an editable default until the FvDesigner manual is checked.

- Kanıt: üretici belgesi ([kaynak](https://vec-tech.by/assets/images/pdf/instruction/fatek-hmi.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 23. noVNC 1.7.0 is the current release (28 April 2026); its core is MPL-2.0 and it needs an HTTPS page.

JavaScript; npm package @novnc/novnc 1.7.0 is now an ES module. HTML/CSS are BSD-2-Clause, the font OFL, and app/images CC BY-SA 3.0, so use your own icons. Since 1.4.0 a secure context is required: a LAN install must serve TLS (localhost is exempt). API: viewOnly, scaleViewport, qualityLevel, compressionLevel, sendCredentials, approveServer, toBlob (useful for thumbnails). Minimum browsers: Chrome/Edge/Firefox 89, Safari 15. MPL-2.0 is generally compatible with an AGPL-3.0 product (my reading, not legal advice).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://api.github.com/repos/novnc/noVNC/releases/latest))
- Denetim: kritik, ayrıca doğrulanmadı

### 24. noVNC supports a fixed set of security types and none of the TLS-tunnelled VeNCrypt subtypes.

Accepted types: 1 None, 2 VNC Auth, 6 RA2ne, 16 Tight (NOTUNNEL only; no-auth, VNC auth or Unix login), 19 VeNCrypt 0.2 (effectively Plain), 22 XVP, 30 Apple, 113 UltraVNC MS-Logon II. Versions 3.3, 3.6, 3.7, 3.8 and several newer strings are mapped to 3.3 to 3.8. RealVNC 7 with forced encryption (types 13 and 5) fails, per issue 1788. A Siemens Unified panel with its default TLS on will therefore need TLS terminated in the gateway or switched off on the panel.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/novnc/noVNC/issues/1788))
- Denetim: kritik, ayrıca doğrulanmadı

### 25. Embedded servers that only send 16-bit colour can fail in noVNC.

noVNC always requests 24-bit depth and expects the server to convert, except for one Intel AMT special case. Issue 1785 reports failure with a 16-bit-only server on a Siemens 808D CNC; it was closed without a fix, the maintainer calling such a server faulty. Another report describes an invisible mouse pointer on Siemens HMIs, worked around by drawing a local arrow cursor. The gateway may need a per-device option to transcode pixel format, and the UI needs an always-visible cursor option.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/novnc/noVNC/issues/1785))
- Denetim: kritik, ayrıca doğrulanmadı

### 26. A WebSocket-to-TCP proxy is mandatory, and websockify is the reference implementation.

websockify v0.13.0 (12 Feb 2025), Python 3.6+, LGPL-3.0, with token plugins (one port, many targets), authentication plugins, TLS and client-traffic recording. It only forwards bytes: it cannot hide the VNC password from the browser or enforce view-only. The product should embed its own small RFB-aware relay in its backend and use websockify only as a reference.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/novnc/websockify))
- Denetim: kritik, ayrıca doğrulanmadı

### 27. View-only must be enforced by filtering RFB client messages in the gateway.

RFC 6143 client messages: 0 SetPixelFormat (20 bytes), 2 SetEncodings (4 + 4n), 3 FramebufferUpdateRequest (10), 4 KeyEvent (8), 5 PointerEvent (6), 6 ClientCutText (8 + length). In view-only mode forward only 0, 2 and 3 and drop 4, 5 and 6. Remove unknown pseudo-encodings from SetEncodings so extension messages with other lengths never appear, and close the session on any unknown type (this design step is mine). The RFC calls VNC authentication (DES challenge, password cut to 8 characters) cryptographically weak and unsuitable for untrusted networks.

- Kanıt: üretici belgesi ([kaynak](https://www.rfc-editor.org/rfc/rfc6143))
- Denetim: kritik, ayrıca doğrulanmadı

### 28. Apache Guacamole 1.6.0 (22 June 2025) is still the latest release and covers both VNC and RDP, but fits poorly as an embedded default.

Apache-2.0. VNC options include read-only, color-depth, encodings, swap-red-blue, cursor and repeater dest-host. RDP security modes: any, nla, nla-ext, tls, vmconnect, rdp. Recording via recording-path, with keystrokes excluded unless recording-include-keys is set; guacenc converts to video. It needs the guacd daemon plus a Java web application, and no native Windows guacd was found. Its VNC library, libvncclient, negotiates None, VNC Auth, TLS, VeNCrypt, ARD and MS-Logon II but not Tight (16), so a panel offering only type 16 would fail.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://guacamole.apache.org/doc/gug/configuring-guacamole.html))
- Denetim: ayrıca doğrulanmadı

### 29. IronRDP gives an embeddable browser RDP client under a permissive licence.

Rust, MIT OR Apache-2.0. Web component @devolutions/iron-remote-desktop with an RDP backend package. Supports TLS 1.2/1.3, NLA/CredSSP (NTLM, Kerberos), RemoteFX and RDP 6 bitmap decoding, and RDCleanPath for gateway-mediated connections. Actively developed: viewer 0.2.0 on 19 Dec 2026. A small server crate exists that can act as an RDP simulator. The browser still needs a server-side relay; Devolutions Gateway (MIT/Apache-2.0, 2027.1.0 of 9 Dec 2026, Windows installer, recording, VNC and RDP web clients) is a useful reference.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/Devolutions/IronRDP))
- Denetim: ayrıca doğrulanmadı

### 30. Government guidance supports view-only defaults, time-limited access, a jump point and session recording for OT.

Joint advisory AA25-343A (Dec 2025) describes attackers finding internet-exposed VNC on HMIs and logging in with default or weak passwords. It recommends no public exposure, time-limited remote access, IP allowlists, unique passwords, separating and auditing view and control, limiting remote accounts to view-only, and backups of HMI logic, configuration and firmware. The April 2026 CISA zero-trust-for-OT paper adds jump hosts with MFA, recording of privileged sessions stored outside the OT network, and just-in-time access.

- Kanıt: üretici belgesi ([kaynak](https://files.dep.state.pa.us/Water/BSDW/Cyber/AA25-343A-pro-russia-hacktivists-conduct-attacks.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 31. The OpenStack console proxy is a proven open pattern for browser VNC with short-lived tokens.

The API issues a URL with a token, the proxy validates it (token_ttl default 600 seconds) and maps it to the private VNC host and port. HTTPS protects the browser leg; VeNCrypt with X.509 certificates can protect the proxy-to-server leg. The browser never learns the device address.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://docs.openstack.org/nova/latest/admin/remote-console-access.html))
- Denetim: ayrıca doğrulanmadı

### 32. LibVNCServer is a capable base for a panel simulator, though the simplest route may be a small self-written RFB server.

LibVNCServer 0.9.15 (22 Dec 2024), C, GPL-2.0-or-later: security types None and VNC Auth, WebSocket support, and a password list with a view-only split (authPasswdFirstViewOnly). Windows builds are documented only by cross-compiling. It cannot imitate the Siemens Tight/SICR handshake, 16-bit-only colour or a one-client limit without extra code, so those cases need a self-written test server.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/LibVNC/libvncserver))
- Denetim: ayrıca doğrulanmadı

### 33. Permissive alternatives exist for simulation and automated VNC testing.

rustvncserver (Rust, Apache-2.0, 2.2.x, VNC authentication, 11 encodings, Windows and Linux) is an easy simulator core. vncdotool 2.0.0 (11 Dec 2026, Python 3.11+, MIT) can log in, click, type and capture PNG for tests and thumbnails. neatvnc (C, ISC) defines Tight, VeNCrypt and RSA-AES types but targets Linux. TigerVNC 1.16.2 (26 Mar 2026, GPL-2.0) is good for interoperability and TLS tests.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://docs.rs/crate/rustvncserver/2.2.1/source/README.md))
- Denetim: ayrıca doğrulanmadı

## Öneriler

- Build an RFB-aware gateway into the backend rather than a plain byte proxy. It connects to the panel, completes the RFB handshake (3.3/3.7/3.8; None, VNC Auth, Tight with the Siemens SICR quirk) and offers the browser security type None over an authenticated wss connection. The VNC password never leaves the server.
- Enforce view-only in the gateway by dropping message types 4, 5 and 6, and treat noVNC's viewOnly property as display behaviour only. Log every change from view to control.
- Default every session to view-only. Require a separate control permission, a reason, an optional second-person approval, a visible countdown and an idle timeout. Add a warning that someone may be standing at the machine.
- Issue single-use session tokens valid for about 60 seconds to open, bound to user, device and mode. Allow connections only to devices in the inventory, never to a free-form host and port.
- Store screen access per device model as data: method (vnc, web link, vendor tool, none), default port, licence needed, maximum clients, password rules, view-only mechanism, how to enable it, and evidence level. Keep the port editable everywhere.
- Respect client limits with a per-device session queue (Mitsubishi 1, ABB CE 1, Siemens Comfort 3, Unified recommended 3). Make background thumbnails opt-in and skip them on one-client panels.
- Validate passwords per model in the credential form: Siemens Unified exactly 8 characters, Omron NA 5 to 8, Omron NB numeric without leading zeros, all classic VNC at most 8. Warn on known defaults (Weintek 111111, ABB empty, probably Delta 12345678).
- Add TLS support to the gateway's panel side (VeNCrypt with certificate pinning) so Siemens Unified could keep its default encryption on. Until that is proven, show a clear 'unencrypted on the plant network' badge.
- Generate a local TLS certificate during installation, because noVNC needs HTTPS for any access other than localhost.
- Record the server-to-browser RFB stream with timestamps plus a separate input-event log, and never record typed passwords. Store recordings outside the OT network where possible and apply a retention limit.
- For Schneider, Omron NS and LS, show an honest 'no embedded view' state with a link to the vendor's web view or tool instead of a broken VNC button.
- For industrial PCs, support VNC through the same gateway first, then RDP with IronRDP. Keep Guacamole as an optional external integration, not a bundled dependency, because it adds guacd and Java.
- Write a small self-made RFB simulator with profiles: Siemens Tight/SICR, 16-bit-only, one-client limit, RFB 3.3, wrong password, slow link, and disabled after reboot. Use vncdotool and TigerVNC for interoperability tests.
- Add health checks for screen access: port reachable, RFB version, offered security types, and warnings for 'no password' and for Siemens firmware below the SSA-538778 and SSA-542525 fix levels. Read only the initial handshake and never guess passwords.
- Do not use industrialmonitordirect.com as a source for the device library. Its pages contradicted each other and vendor documents repeatedly during this research.

## Açık sorular

- Which security type does each non-Siemens panel actually offer (2 or 16), and which RFB version? No vendor document reviewed states this; it needs real devices or a user-submitted handshake log.
- Which encryption does Siemens Unified use when 'secure communication' is on? TigerVNC compatibility suggests VeNCrypt with X.509, but this is unverified.
- Does Siemens Basic Panel 2nd generation still need a paid Sm@rtServer licence, and how many clients does it allow? Only search excerpts were available.
- What are the ports, licence and encryption of SmartServer on Unified Basic Panels in V21?
- What are the default VNC ports for Mitsubishi GOT2000, Omron NB, FATEK P5 and LS XP-VNC/XP-Remote? The Mitsubishi screen design manual SH-081220ENG (82 MB) should answer the first, but it was too large to read here.
- Does Delta DOP-100 use the same port, default password and menu path as DOP-W, and do DOP-300 panels have VNC? Delta's official files require accepting download terms, which I did not do.
- Does Rockwell PanelView Plus 7 Performance Series B provide VNC, and from which firmware? Rockwell pages returned HTTP 403, so a person should check 2711P-UM008 and the View Designer help.
- Does any Schneider Harmony model offer a native VNC server, and which port does Web Viewer use? The Operator Terminal Expert feature guide in the software's Help menu should settle it.
- How is VNC configured on ABB CP600 second generation (Linux): port, client limit and view-only option?
- Search excerpts mention CVE-2024-55025, a missing access check in VNC on Weintek cMT-3072XH2 (EasyWeb 2.1.53, OS 20231011). I did not open an advisory, and the fixed version is unknown.
- Is approval by a second person wanted for control sessions, or is a permission plus audit entry enough? This is a product decision for the owner.
- Research limits: Firecrawl had no credits, so only WebSearch, WebFetch and direct reading of public source files were used. WebFetch automatically kept copies of some PDFs in the session's tool-results cache; nothing was written to the project folder. Several vendor manuals were read from distributor-hosted copies and may not be the newest edition.
