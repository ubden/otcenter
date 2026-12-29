# Teknoloji ve kurulum

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

Recommended: a Rust 1.101 workspace (tokio 1.55, axum 0.8) built as one executable with an embedded React 19 and React Flow 13 UI. It runs as a Windows service or systemd unit and ships as an Inno Setup installer, .deb and .rpm.

Rust is the only compared stack where every protocol family you need now has a permissively licensed client, and reusable test servers exist for S7, Modbus, OPC UA, FTP and VNC. It produces a single native binary with no runtime to install. Rust, MSVC and Node are already on the machine; Go and Docker are not.

.NET 10 is the runner-up. Its OPC UA stack is now MIT, but its popular S7 client last shipped in August 2023 and Native AOT excludes several ASP.NET features. Node's single-executable mode is still under active development. Go has mixed driver maturity.

Main risks:
- Rust S7, SLMP and FINS crates are young, with one main author each. Put every driver behind one trait and test it on hardware before release.
- PROFINET DCP on Windows needs Npcap, which may not be bundled.
- No Azure public-trust signing for Turkish organisations.
- Engineering-tool automation cannot run inside a service.

CIP, SLMP and FINS simulators must be written in-house. Nothing was compiled or run; library claims come from registries and READMEs.

## Bulgular

### 1. Development machine confirmed ready for a Rust plus web build; Go and all installer tools are missing

Read-only check: rustc 1.101.0 (2026-12-22, equal to the current stable channel dated 2026-12-24), cargo 1.101.0, Node 24.23.0, .NET SDK 10.0.400, 61 GB free. pnpm reports 12.31.0. Absent: go, docker, python, java, makensis, iscc (Inno Setup), wix. Python-based simulators (python-snap7, cpppo, pymodbus) are therefore not usable without an extra install.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://static.rust-lang.org/dist/channel-rust-stable.toml))
- Denetim: doğrulandı. Re-run locally with read-only version checks: rustc and cargo 1.101.0, node 24.23.0, pnpm 12.31.0, dotnet 10.0.400, 61 GB free. Not found: go, docker, python, java, makensis, iscc, wix, candle. The Rust channel file shows 1.101.0 as current stable. 'Ready' was tested only as tool presence; nothing was compiled.

### 2. Rust S7 classic: a pure-Rust async client with block upload/download plus a matching simulator exists, but it is very young

snap7-client, snap7-server and snap7-partner 0.1.7 (MIT, 2026-05-09). All 8 client versions were published 6-9 May 2026. README claims: list blocks, block info, upload, full upload, download, SZL, order code, CPU info, protection level, clock, CRC compare, optional TLS. README lists as missing: diagnostic buffer, UDT/SDB upload, multi-block download, S7CommPlus multi-read. The same API also exposes stop, memory reset, format and force, so it must be wrapped by an allow-list. No real-CPU test list was seen in the README parts read.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/cool0looc/rs-snap7/HEAD/README.md))
- Denetim: doğrulandı. crates.io shows 8 versions, all from 6-9 May 2026, latest 0.1.7, MIT, with nothing since. The README lists block upload/download and a server, and says the API may change before 1.0. It mentions no tests on real CPUs. Vendor the source or keep it behind an interface.

### 3. Second Rust S7 option with better test discipline: s7-rust, from the python-snap7 author

s7-rust 0.1.0, MIT, MSRV 1.89, only dependency is chrono. Block list/upload/download/delete, SZL, diagnostic buffer, LOGO! 0BA7/0BA8 VM addresses, S7-200 PPI over serial, PROFINET DCP frame encode/decode, and a server emulator. Checked against a shared conformance corpus; real S7-1200/1500 tested for reads only, with PUT/GET enabled. Not on crates.io, so it must be pinned to a git commit. Its client examples are synchronous, so calls would run in spawn_blocking.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/gijzelaerr/s7-rust/HEAD/README.md))
- Denetim: doğrulandı. Cargo.toml: version 0.1.0, Rust 1.89 minimum, MIT. It is not on crates.io, so it needs a pinned git dependency. The README claims real S7-1200/1500 tests for reads only; writes and block transfer are untested on hardware.

### 4. S7-1200/1500 with PUT/GET disabled needs S7CommPlus over TLS; Rust support is weeks old

s7commplus-rust 0.3.0 (MIT, 2026-12-25, first release 2026-12-15): TLS with certificate SHA-256 pin or CA, user password, symbolic tags, CPU state, identification. Real CPUs tested for reads only. A German README of a separate C# driver states TLS needs S7-1200 firmware V4.3 or later, S7-1500 V2.9 or later, and TIA V17 or later. The crate also contains an older non-TLS session-key handshake: leave that path out and use only TLS with operator-supplied credentials. Its zlib-dicts feature adds LGPL data and is off by default. This gives data and identity, not project upload.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/gijzelaerr/s7commplus-rust/HEAD/README.md))
- Denetim: doğrulandı. crates.io: 0.1.0 on 15 Dec, 0.2.0 on 23 Dec and 0.3.0 on 25 Dec 2026, MIT. Its README reports reads only on real CPUs and an LGPL-3.0 dictionary part. The older C# project independently shows the protocol works for S7-1200 V4.3+ and S7-1500 V2.9+ with TIA V17+ (TLS 1.3 needs S7-1200 V4.5+). Reverse-engineered and unsupported by Siemens: experimental, read-only.

### 5. The C and .NET/Node S7 alternatives are stale or carry copyleft

S7netplus 0.20.0 last published 2023-08-03. Sharp7 1.1.84 exists on NuGet. Node: nodes7 0.3.18 dates from 2022-07; the maintained fork @st-one-io/nodes7 1.1.3 (2026-11-18) is GPL-3.0-or-later; node-snap7 1.0.9 (2025-08) needs a native addon. rust-snap7 1.142.3 (2026-07-17) statically links the C++ Snap7 and is MulanPSL-2.0, whose AGPL compatibility I could not confirm.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://api.nuget.org/v3/registration5-gz-semver2/s7netplus/index.json))
- Denetim: ayrıca doğrulanmadı

### 6. Modbus is solved in Rust, client and server, including device identification

tokio-modbus 0.17.0 (MIT or Apache-2.0, 2025-10-22, about 560k downloads in 90 days). TCP, RTU, RTU-over-TCP; async and sync; TCP and RTU server features usable as simulator. FC17 Report Server ID since 0.15.0, FC43/14 Read Device Identification since 0.16.4, custom function codes supported. .NET equals: NModbus 3.0.83, FluentModbus 5.3.2 (MIT).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/slowtec/tokio-modbus/HEAD/CHANGELOG.md))
- Denetim: doğrulandı. tokio-modbus 0.17.0 (22 Oct 2025), MIT or Apache-2.0. CORRECTION: device identification (FC43/14) arrived in 0.16.4, but 0.16.3-0.16.5 are yanked, so require 0.17.0 or later. Many PLCs do not answer FC43/14, so the driver needs a fallback.

### 7. rodbus must not be used, not even as a test peer

rodbus 1.6.0 (2026-10-29) is under a non-commercial, non-production licence and is not open source. Its README says section 2.6 forbids using the library, docs or binaries to design, test or validate another implementation of the protocol. That is incompatible with an AGPL product. Add it to the cargo-deny ban list.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/stepfunc/rodbus/HEAD/README.md))
- Denetim: kritik, ayrıca doğrulanmadı

### 8. EtherNet/IP for Logix: rust-ethernet-ip is the best-evidenced Rust driver found

1.2.1, MIT, 2026-08-23, MSRV 1.88, TCP 44818, mostly Unconnected Send explicit messaging. Published hardware matrix: 5069-L330ERM fw38, 5069-L320ERMS3 fw35, 1769-L18ER fw33, 1756-L81ES fw37, 1756-L75 fw33. Tag and UDT discovery, route paths, batching. Scope is CompactLogix and ControlLogix tags only: no Micro800, SLC/MicroLogix, or ACD project upload.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/sergiogallegos/rust-ethernet-ip/main/docs/HARDWARE_COMPATIBILITY.md))
- Denetim: kritik, ayrıca doğrulanmadı

### 9. Micro800, SLC 500, MicroLogix and Omron NJ/NX tag access need a second CIP library

libplctag v2.7.4 (2026-12-27, MPL-2.0 or LGPL-2+, C, tested on Windows x64/ARM64, Ubuntu and Alpine): ControlLogix, Micro850, PLC-5, SLC, MicroLogix, Omron NX/NJ, Modbus TCP; reads the CIP Identity object with @identity. No crate named libplctag exists, so FFI bindings are needed. Pure-Rust alternative ciplink 0.4.1 (MIT, 2026-12-28, first release 2026-10-20) covers Logix, Micro800 and SLC/MicroLogix through PCCC, but uses blocking I/O and is two months old.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/libplctag/libplctag/release/README.md))
- Denetim: ayrıca doğrulanmadı

### 10. Mitsubishi SLMP: device access and identity are available in Rust, file control is not

plc-comm-slmp 5.2.0 (MIT, 2026-09-02, first release 2026-07-06, single author): async, binary 3E/4E, TCP or UDP, per-model profiles, read_type_name, read_cpu_operation_state, read_latest_self_diagnosis_error_code, and raw_command for unimplemented commands. Alternative slmp 0.1.23 (MIT, 2026-01-02) supports 4E on Q and iQ-R and marks file control as not implemented. A program backup over SLMP would have to be hand-written on raw_command.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://docs.rs/plc-comm-slmp/5.2.0/plc_comm_slmp/struct.SlmpClient.html))
- Denetim: kritik, ayrıca doğrulanmadı

### 11. Omron FINS: a small MIT Rust crate covers memory areas and run/stop, nothing more was documented

omron-fins 0.6.0 (MIT, 2026-10-26, about 350 downloads in 90 days): CIO, WR, HR, DM, AR read/write, fill, forced set/reset, transfer, run/stop, automatic split into 700-word commands. The README sections I read did not mention program-area or file-memory commands. The Node equivalent omron-fins 0.5.0 dates from 2021-07 and the Go ones from 2019-2024. FINS framing is small enough to own in-house.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/deviagomendes/omron-fins-rs/HEAD/README.md))
- Denetim: ayrıca doğrulanmadı

### 12. OPC UA in Rust is adequate for client and simulator; .NET has the stronger, now MIT-licensed stack

async-opcua 0.20.1 (MPL-2.0, 2026-12-21, about 200k downloads in 90 days): opc.tcp binary, all client services, server with demo samples, policies from None up to Aes256-Sha256-RsaPss, X.509 and user/password. Not audited or certified, tracks only the latest stable Rust, frequent breaking changes. OPC Foundation .NET 2.0.4 is MIT on NuGet, AOT-friendly and regression-tested with the CTT. Node: node-opcua 2.198.5 (MIT, 2026-12-23).

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/FreeOpcUa/async-opcua/HEAD/docs/compatibility.md))
- Denetim: ayrıca doğrulanmadı

### 13. SNMP, serial, FTP/SFTP and SQLite are mature in Rust

snmp2 0.5.3 (v1/v2c/v3, traps, MIT or Apache, 2026-11-02) and async-snmp 0.20.2; serialport 4.10.1 (MPL-2.0) and tokio-serial 5.5.0 (MIT); suppaftp 13.1.0 (FTP/FTPS client, 2026-11-28); russh 0.67.1 and russh-sftp 4.0.0 (Apache-2.0); rusqlite 0.44.0 (MIT, 2026-12-10); vnc-rs 0.6.1 client; surge-ping 0.9.1.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://crates.io/api/v1/crates/rusqlite))
- Denetim: kritik, ayrıca doğrulanmadı

### 14. Embedded git: use git2 with vendored libgit2, because gix still cannot push

git2 0.22.0 (MIT or Apache-2.0, 2026-12-20) needs libgit2 2.0.0, which is bundled and built statically; libgit2 is GPLv2 with an explicit linking exception. The https/ssh features are optional. gix 0.91.0 (2026-11-22) supports commit from tree, tree edit, diff, status, clone and fetch, but its status table lists push, checkout/restore and signed commits as not done. No external Git for Windows is needed.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/GitoxideLabs/gitoxide/HEAD/crate-status.md))
- Denetim: kritik, ayrıca doğrulanmadı

### 15. Images should not live in git; an embeddable deduplicating backup engine exists

rustic_core 0.15.0 and rustic_backend 0.9.0 (Apache-2.0 or MIT, 2026-12-27) read and write the restic repository format with encryption and deduplication. The authors warn the API is early-stage. Alternative building blocks: blake3 1.8.9, fastcdc 5.0.0, zstd 0.14.6. For NAS/cloud copies: opendal 0.60.0 (Apache-2.0) or object_store 0.14.3. The restic format has the benefit that the standalone restic tool can restore even if the product is gone.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/rustic-rs/rustic_core/main/README.md))
- Denetim: kritik, ayrıca doğrulanmadı

### 16. PROFINET DCP discovery on Windows needs Npcap, which cannot be bundled

DCP is raw Ethernet, so Windows needs a packet driver. Npcap is not open source; the free licence allows installation on 5 systems and no redistribution. OEM redistribution starts at 6,980 USD per quarter or 39,980 USD perpetual for small companies. Npcap itself advises open-source authors to ask users to install it. Rust side: pcap 2.5.0 for Windows; rawether 0.2.0 covers Linux, macOS and FreeBSD only. Make DCP optional and detect Npcap; on Linux use AF_PACKET with CAP_NET_RAW.

- Kanıt: üretici belgesi ([kaynak](https://raw.githubusercontent.com/nmap/npcap/master/LICENSE))
- Denetim: kritik, ayrıca doğrulanmadı

### 17. Node 24 single executable is not yet a comfortable base for this product

SEA is stability 1.1 (active development) in v24.24: one embedded CommonJS script, native addons must be written to a temp file and loaded with process.dlopen, and the Linux build excludes Alpine. postject is still 1.0.0-alpha.6 from 2023. node:sqlite is release candidate (1.2) with online backup. Windows service support is weak: node-windows is 1.0.0-beta.8 from 2022-08. Protocol gaps: mcprotocol last released 2021 and declares no licence.

- Kanıt: üretici belgesi ([kaynak](https://nodejs.org/docs/latest-v24.x/api/single-executable-applications.html))
- Denetim: kritik, ayrıca doğrulanmadı

### 18. .NET 10 is a solid runner-up, but AOT removes useful parts and self-contained builds are larger

.NET 10 is LTS and .NET 11 STS; both end 2028-11-14. In Native AOT, MVC, Session and non-JWT authentication are unsupported, SignalR and Minimal APIs partial, and there is no dynamic assembly loading or built-in COM. Good libraries: OPC UA 2.0.4, SSH.NET 2026.0.1, FluentFTP 55.1.0, LibGit2Sharp 0.32.0, first-party Windows service hosting. HslCommunication points to its own vendor licence page rather than an open-source licence, so check it before any use.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/native-aot))
- Denetim: kritik, ayrıca doğrulanmadı

### 19. Go would work but its OT drivers are uneven and the toolchain is not installed

Strong: go-git v5.19.5, modernc.org/sqlite v1.64.0 (no cgo), kardianos/service v1.3.0, gosnmp v1.47.0, ftpserverlib v0.35.1, simonvetter/modbus v1.6.4. Weaker: gologix is v0.48.0-beta, gopcua v0.9.5 is pre-1.0, gos7 has no tagged release, go-mcprotocol last changed 2021, gofins 2019-2021. Compile times would be much shorter than Rust, which is its main advantage here.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://proxy.golang.org/github.com/danomagnum/gologix/@latest))
- Denetim: ayrıca doğrulanmadı

### 20. Installer choice: Inno Setup for Windows; WiX, MSIX, Velopack and Tauri fit worse

Inno Setup 7.1.1 and 6.7.4 (both 2026-10-28): the licence permits any use including commercial. WiX 7.0.1 needs explicit EULA acceptance (AcceptEula wix7) even when exempt; the fee applies to revenue-generating use with at least 10,000 USD annual revenue. Velopack 1.2.161 Setup.exe installs per user to LocalAppData and its installer page does not mention services. Tauri 2 builds NSIS or a WiX v3 MSI, defaults to per-user, and needs WebView2 (offline installer adds about 127 MB).

- Kanıt: üretici belgesi ([kaynak](https://docs.firegiant.com/wix/osmf/))
- Denetim: kritik, ayrıca doğrulanmadı

### 21. MSIX can carry a service but adds constraints without benefit here

Packaged services need Windows 10 2004 or later, admin rights at install, a restricted capability in the manifest, and no service dependency outside the package. That excludes older plant PCs. Keep MSIX only as a possible later Store channel.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/windows/msix/packaging-tool/convert-an-installer-with-services))
- Denetim: ayrıca doğrulanmadı

### 22. Code signing: Azure Artifact Signing public trust is not offered to Turkish entities; SignPath Foundation is the realistic free route

Artifact Signing public trust covers organisations in the US, Canada, EU, UK, Australia, New Zealand, Japan, South Korea, Singapore, Switzerland, Norway and Israel; individuals only in the US and Canada; from 9.99 USD per month. SignPath Foundation is free but requires an OSI licence for all components, no commercial dual licensing, an existing release, verifiable reputation, MFA, manual approval of each release, an uninstaller, and no vulnerability-finding features. The certificate names SignPath Foundation as publisher.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart))
- Denetim: kritik, ayrıca doğrulanmadı

### 23. SmartScreen will warn on early releases even when signed

EV certificates no longer bypass SmartScreen. Reputation builds per file hash and per publisher over several weeks and hundreds of installs; unsigned files restart from zero at every version. Files from trusted intranet locations may be exempt. Publish SHA-256 sums and an install note from the first beta.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation))
- Denetim: ayrıca doğrulanmadı

### 24. Run as a service, with a separate small user-session helper

Services run in session 0 and cannot show UI; Microsoft recommends a separate GUI process talking over IPC with an ACL. windows-service 0.8.1 (Mullvad, 2026-05-08) handles the SCM side, tray-icon 0.29.0 the tray. Vendor engineering tools that need a logged-in desktop must be driven from the helper, not the service (inferred).

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services))
- Denetim: kritik, ayrıca doğrulanmadı

### 25. NAS targets must be UNC paths with stored credentials, never drive letters

A service cannot see drive letters mapped in another logon session, and Microsoft advises against net use inside services. A virtual account (NT SERVICE\name) reaches the network as the computer account, which is unlikely to be accepted by a non-domain NAS (inferred). Offer explicit credentials instead: the pure-Rust smb crate 0.13.0 (MIT) avoids Windows session issues and works the same on Linux; SFTP and S3 are alternatives.

- Kanıt: üretici belgesi ([kaynak](https://learn.microsoft.com/en-us/windows/win32/services/services-and-redirected-drives))
- Denetim: kritik, ayrıca doğrulanmadı

### 26. UI: React 19 with React Flow 13 suits a zoomable layout of hundreds of vector-drawn devices

react 19.3.1, @xyflow/react 13.1.0 (MIT, 2026-12-10), vite 8.4.6, tailwindcss 4.3.5, @tanstack/react-query 5.109.0. React Flow 13 is compiled with the React Compiler; onlyRenderVisibleElements exists but is off by default and adds overhead; default zoom range is 0.5 to 2 and must be widened. Nodes are DOM/SVG, so each model drawing stays sharp and clickable. Vendor advice: memoise nodes and avoid shadows and animations at scale.

- Kanıt: üretici belgesi ([kaynak](https://reactflow.dev/learn/advanced-use/performance))
- Denetim: kritik, ayrıca doğrulanmadı

### 27. Canvas libraries are a fallback, not the first choice

konva 10.14.0 with react-konva 19.3.2, and pixi.js 8.24.0 with @pixi/react 9.0.1, are all MIT and current. They suit thousands of animated objects, but SVG drawings would be rasterised and hit-testing, focus and text need extra work. Svelte 5.63 with @xyflow/svelte 2.1.0 is a valid lighter variant with a smaller ecosystem. Vue has no official xyflow package among those checked.

- Kanıt: çıkarım
- Denetim: ayrıca doğrulanmadı

### 28. Charts and VNC viewer are available under compatible licences

echarts 6.1.0 (Apache-2.0, 2026-05-19) for dashboards; uplot 1.6.32 (MIT, last release 2025-03) for dense trends. noVNC 1.7.0 (MPL-2.0, 2026-04-28) supports none, classic VNC, RSA-AES, Tight, VeNCrypt Plain and MSLogonII authentication. It needs WebSocket, so the backend proxies WebSocket to TCP 5900; no separate websockify is required.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/novnc/noVNC/HEAD/README.md))
- Denetim: kritik, ayrıca doğrulanmadı

### 29. Hardware-free tests: five protocols can reuse Rust servers, three must be written

Reuse in-process: S7 (snap7-server 0.1.7 or the s7-rust emulator), Modbus (tokio-modbus server), OPC UA (async-opcua-server 0.20.1), FTP/FTPS (libunftp 0.27.2, Apache-2.0, 2026-12-19), VNC (rustvncserver 2.2.1, Apache-2.0, RFB 3.8, password support). Write in-house: SLMP 3E/4E, FINS UDP/TCP, and a small CIP responder. For CIP, libplctag ships ab_server (C) and the ciplink repo has a ciplink-sim that is not on crates.io. cpppo 6.1.0 is GPL-3.0-or-later and needs Python. Test servers must bind to random loopback ports.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://crates.io/api/v1/crates/snap7-server))
- Denetim: kritik, ayrıca doğrulanmadı

## Öneriler

- ONE STACK: Rust 1.101 workspace, tokio 1.55 + axum 0.8.9, rust-embed 8.14 for the UI, rusqlite 0.44 (bundled SQLite, WAL), git2 0.22 (vendored libgit2), React 19 + Vite 8 + TypeScript + Tailwind 4 + @xyflow/react 13 + ECharts 6 + noVNC 1.7, with ts-rs or utoipa generating TypeScript types from Rust.
- Why Rust over .NET 10: a single native executable with no runtime, permissively licensed clients for S7, Modbus, CIP, SLMP, FINS, OPC UA, SNMP, FTP and VNC, reusable in-process simulators, and low memory use on old plant PCs (memory advantage is inferred, not measured). Choose .NET 10 instead only if the team cannot maintain Rust.
- Define one Driver trait per capability (identify, health, read, list blocks, backup, restore) with an explicit capability matrix. Keep each protocol in its own crate so a library can be swapped. Never expose the third-party client directly.
- Make drivers read-only by default. Stop, force, format and write functions of the libraries stay unreachable; restore and download go through a separate, confirmed, audited code path. When a device reports protection, return the status 'protected' and stop.
- S7: start with snap7-client for classic blocks and SZL, compare against s7-rust in the same test suite, and keep whichever passes on real hardware. Use S7CommPlus only over TLS with operator-supplied credentials; exclude the legacy session-key handshake.
- Storage split: git for project files, block exports and text; a restic-format repository through rustic_core for panel and disk images; SQLite for inventory, jobs and audit. Pin the rustic_core version and add a restore test to CI.
- Ship as a Windows service named under a virtual account, plus an optional tray helper in the user session over an ACL-protected named pipe. The UI opens in the default browser on localhost; LAN access is an explicit opt-in with TLS (rustls, rcgen) and a firewall rule.
- Put vendor engineering-tool automation (for example TIA Openness, which is a .NET API) in separate helper executables that speak JSON-RPC over stdio or a named pipe, so the core stays independent of vendor software and its licences.
- Installers: Inno Setup 7.1 (or 6.7 if 32-bit-era hosts matter) for Windows; cargo-deb 3.8 and cargo-generate-rpm 0.21 with a systemd unit for Linux. Do not use Tauri or Electron as the shell for version 1.
- Apply to SignPath Foundation as soon as a first public release exists; until then publish unsigned betas with SHA-256 sums. If an eligible EU or other listed legal entity is available, Artifact Signing is the faster route.
- PROFINET DCP: optional feature that detects a user-installed Npcap; never bundle it. The main discovery path should be IP-based (ports, Modbus FC43/14, S7 SZL, CIP List Identity, SNMP), run only on ranges the operator enters.
- Enforce licences in CI with cargo-deny and cargo-about. Allow MIT, Apache-2.0, BSD, ISC, MPL-2.0, LGPL and GPL-3.0-compatible terms; ban rodbus, HslCommunication and any crate with a non-standard licence.
- Build tuning for 4 vCPU and 8 GB: many small crates, few heavy derives in the core, no fat LTO in development builds, cap cargo at 2-3 parallel jobs if memory runs short, and build release packages in CI.
- Simulator-first order: Modbus, S7, FTP and VNC from existing servers in the first milestone; then own SLMP and FINS responders; then the CIP responder. Each simulator needs fault modes: timeout, refused, protected, truncated reply, wrong model.

## Açık sorular

- None of the Rust S7, SLMP or FINS crates was compiled or tested here; their capability lists are README claims. Which community users with real CPUs can run a read-only acceptance test before the first release?
- Is there a legal entity in an Artifact Signing country, or should the project commit to SignPath Foundation, whose certificate shows the Foundation as publisher and which forbids commercial dual licensing?
- Must old hosts such as Windows 7 or Server 2012 be supported? I did not verify the minimum Windows version for the current Rust MSVC target.
- MulanPSL-2.0 compatibility with AGPL-3.0 (rust-snap7) is unknown: the gnu.org licence list timed out. MPL-2.0 is expected to be compatible through its secondary-licence clause, but the Mozilla FAQ text I read names only GPL and LGPL.
- Does TIA Portal Openness V20/V21 require .NET Framework 4.8, or is modern .NET supported? Only unofficial sources mention 4.8, so check the Siemens readme before designing the helper.
- Is libplctag worth an FFI dependency for Micro800, SLC, MicroLogix and Omron NJ/NX, or is the young pure-Rust ciplink acceptable after testing?
- React Flow performance with several hundred detailed SVG devices is assumed from vendor guidance, not measured. A short prototype with 500 nodes on a typical plant PC should decide whether level-of-detail drawings are needed.
- The last Snap7 C++ release date and licence were not confirmed, because the project page returned no useful release data.
- Research limits: the Firecrawl account ran out of credits and the GitHub API rate-limited this address, so repository activity metrics such as stars and open issues were not collected.
