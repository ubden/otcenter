# Proje dosya biçimleri ve fark alma

> Araştırma tarihi: 29 Aralık 2026. Bulgular İngilizce tutuldu. Hiçbiri gerçek cihazda denenmedi.

## Özet

Project files fall into three groups.

1. Open or exportable text: L5X, SimaticML/SCL, SIMATIC SD (.s7dcl/.s7res), CXT, XEF, SMBP (one sample seen as plain XML), CODESYS file-based storage and PLCopen XML.
2. Known containers with proprietary contents: ZAP and STU (ZIP), MER/APA/GXW (OLE/CFB), CXOB (reportedly tar.gz), GX3 (archive with internal databases), ACD (archive plus binary databases).
3. Opaque: Delta, FATEK, LS, .mwp, .psb. I found no open parser for these.

Recommended design: keep the byte-exact original in a SHA-256 blob store and restore only from that. Git holds a manifest, LFS-format pointers and derived, normalised text used only for diffing. A changed hash does not prove changed logic: TIA's data file only grows, and Rockwell encoded content changes on every export.

For git, use a bundled git binary or libgit2 2.0 (git2-rs 0.22.0). Gitoxide cannot push yet. Use SHA-1 repositories for now.

I found no reusable open-source ladder renderer for L5X or SimaticML, so plan to build one on a common rung model.

Limits: I had no sample files. Container signatures marked "community" come mostly from a file-extension statistics site and need checking against real projects. Several vendor pages returned 403, and most pages were read through a summarising fetch tool.

## Bulgular

### 1. TIA .zapXX is a ZIP-compatible archive, and Openness can create it in four modes

Project.Archive(DirectoryInfo, targetName, ProjectArchivationMode). Modes: None, DiscardRestorableData, Compressed, DiscardRestorableDataAndCompressed. Siemens describes the compressed result as a zip-compatible archive. The internal data file grows with every modification; the DiscardRestorable modes reorganise it so only the latest object versions remain, and leave out the IM and tmp folders. The project must be saved first, otherwise an EngineeringTargetInvocationException is thrown. The target name needs the correct .zapNN extension or the TIA GUI cannot retrieve it. V21 uses .zap21. Community statistics for .zap17: 99% ZIP, 25-120 entries, including System-PEData and UserFiles. Probe: PK 03 04.

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v21/tia-portal-openness-api-for-automation-of-engineering-workflows/tia-portal-openness-api/functions-for-projects-and-project-data/archiving-and-retrieving-a-project))
- Denetim: doğrulandı. Confirmed in a different Siemens document, the V16 Openness manual 11/2019 pp. 115-118: the Archive signature, all four modes, the zip-compatible result, removal of history plus IM and tmp data, the exception on unsaved changes, and the need for the right .zapNN extension. ADD: archives made with None or DiscardRestorableData are plain folders and cannot be retrieved through the API; older versions need RetrieveWithUpgrade. Not verified: V21 behaviour (page returned 401), .zap21, and the .zap17 community statistics.

### 2. In a TIA project the .apXX file is only a small entry file; the content is in System/PEData.plf, which behaves as an append-only log

A forensic write-up shows changes appended to the end of PEData.plf, with readable markers for change sets, save and close, plus a clear-text XML-like DownloadLog holding nanosecond Unix timestamps. A file-statistics site reports .ap17 as an XML file of about 7.7 KB. Consequence: every save changes the hash even when logic is unchanged, and raw .plf versions grow steadily. The hash is an integrity check, not a logic-change signal.

- Kanıt: topluluk ([kaynak](https://blog.nviso.eu/2022/04/20/investigating-an-engineering-workstation-part-3/))
- Denetim: kısmen doğru. The security write-up confirms append behaviour, commit and close markers and download log entries in PEData.plf. It was tested on V15.1 only. Independent support: Siemens' V16 Openness manual says the internal data file grows with every modification. Not checked: the .ap17 size and format, and whether merely saving always changes the hash. Do not rely on undocumented markers for change detection.

### 3. SIMATIC SD is Siemens' official git-friendly text format, but it is lossy and not a full backup

V21 help: covers LAD, FBD, SCL, DBs and PLC data types for S7-1200/1500. Each block yields .s7dcl (code) and, if multilingual comments exist, .s7res. Not exported or restricted: know-how-protected and write-protected blocks, supervisions and alarms, SiVArc, the AT construct, several block/DB attributes, and the IEC Check attribute. STL is unsupported and blocks with STL networks fail. Block number appears only if set manually. LAD exports made before V20 Update 4 must be regenerated because the format changed. The V20 and V21 readmes add: OB type is lost on export (re-import creates a cycle OB), octal display becomes hex, and comments are missing in projects upgraded to V20. The V21.1 readme lists only the octal point. Import overwrites a block with the same name.

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v21/creating-and-managing-blocks/exporting-and-importing-blocks-in-simatic-sd-format-s7-1200-s7-1500-s7-1200-g2))
- Denetim: kısmen doğru. The Siemens page served only its table of contents, so the detailed list of exclusions is NOT verified. Independent support for 'lossy': an open-source tool reports that LAD/FBD blocks containing STL networks cannot be exported this way, and a Siemens forum report describes V20 re-import damaging multi-instance calls. The conclusion (keep the .zapNN archive as the real backup, use SD only for diffs) is sound.

### 4. The TIA Version Control Interface export format depends on object type and TIA version

V21: LAD/FBD as .xml or .s7dcl+.s7res; SCL as .xml, .scl or SD; STL as .xml or .awl; GRAPH only .xml; DB as .xml, .db or SD; UDT as .xml, .udt or SD; F-DB and F-UDT as .xml or SD; tag tables and technology objects only .xml; HMI Unified global scripts as a .js plus .yml pair. V20: LAD, FBD, GRAPH, F-DB, tag tables and technology objects are XML only in VCI. VCI XML no longer writes default values, so older exports show false differences until re-exported. Openness can ask per object through Workspace.GetSupportedFileFormats().

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v21/using-tia-portal-version-control-interface/settings-for-the-version-control-interface/setting-the-export-format/overview-of-export-formats))
- Denetim: doğrulandı. The V21 table was opened and matches, including the note that XML no longer writes default values. That change will show up as a large false diff after an upgrade, so store the TIA version with every export. The V20 comparison and GetSupportedFileFormats() were not checked. Same source as the claim.

### 5. Openness automates both XML and SD export; without unlocking, protected blocks give only their public interface

SD: ExportAsDocuments(DirectoryInfo, baseName) returns DocumentExportResult (State, ExportedDocuments, Messages). XML: PlcBlock.Export(FileInfo, ExportOptions). For a know-how-protected block that is not unlocked, XML export contains only the interface and the attribute list marks it protected, so the product can report 'protected'. Notes from the MIT-licensed project heilingbrunner/tiaportal-mcp: SD needs V20+, PLC types as documents need V21+, a one-time 'Prepare for Simatic SD' step must be done in the TIA GUI, inconsistent blocks must be compiled first, and LAD/FBD blocks with STL networks fall back to XML. Siemens help instead lists exporting uncompilable blocks as an advantage, so test this. Openness needs Windows, an installed TIA Portal and membership of the Siemens TIA Openness user group.

- Kanıt: üretici belgesi ([kaynak](https://docs.tia.siemens.cloud/r/en-us/v21/tia-portal-openness-api-for-automation-of-engineering-workflows/export/import/importing/exporting-data-of-a-plc-device/blocks/exporting-blocks-with-know-how-protection))
- Denetim: doğrulandı. The key point is confirmed in a different Siemens document (V16 Openness manual 11/2019, p. 830): exporting without unlocking gives only the public block interface, and the attribute list marks the block as protected. Protected blocks can be exported but not imported (p. 751), and the PLC must not be online. The tiaportal-mcp README confirms V20+ for blocks, V21+ for PLC types, the one-time GUI step, the STL fallback and the user group. Not verified from Siemens: ExportAsDocuments and DocumentExportResult, which are absent from the V16 manual, and whether uncompilable blocks export.

### 6. I found no open-source library that reads TIA projects without TIA Portal; the one capable library is commercial

jfk-solutions TiaFileFormat (NuGet) reads PLF files and compressed TIA projects from V10.5 to V20 on Windows, Linux and macOS, and extracts program blocks as AutomationML for V11-V20. The README says only a commercial licence is available. Only its sample exporter is MIT. It cannot ship in an AGPL-3.0 product. Without TIA installed, OTCenter can offer blob storage, ZIP listing and metadata, but not block-level diff.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/jfk-solutions/TiaFileFormat))
- Denetim: kritik, ayrıca doğrulanmadı

### 7. Classic STEP 7 .s7p projects can be read openly because they are dBASE databases in a folder tree

DotNetSiemensPLCToolBoxLibrary (C#, LGPL-2.1, no tagged releases) reads Step5 .S5D and STEP 7 V5.5 .S7P projects and reaches TIA only through Openness (folders for V13 to V21). A fork's README also lists MC7 to AWL/DB conversion. S7-Project-Explorer (C++, MIT, announced 2022-10-05) opens .s7p and exports the S7-300/400 variable list as CSV. Back up the whole folder, not only the .s7p entry file.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/jogibear9988/DotNetSiemensPLCToolBoxLibrary))
- Denetim: kritik, ayrıca doğrulanmadı

### 8. Rockwell .ACD can be parsed openly with an Apache-2.0 Python library, but it is alpha quality

hutcheb/acd, PyPI acd-tools 0.3a2 (2026-09-13), Apache-2.0, Python 3.8+. The ACD is an archive with version text, compressed XML (QuickInfo.XML, TagInfo.XML) and binary databases (Comps.Dat, SbRegion.Dat, Comments.Dat, Nameless.Dat, XRefs.Dat). It extracts tags, programs, routines, rungs, UDTs, AOIs and modules, and ConvertAcdToL5x writes L5X. Tested by the author on firmware 15-35. Hardware module metadata does not round-trip. Handling of source-protected routines is not documented. Community signature hint: the file contains the text 'This file was generated by the RSLogix 5000 software'. Use it for read-only diff, never for restore.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/hutcheb/acd))
- Denetim: kritik, ayrıca doğrulanmadı

### 9. Rockwell publishes MIT-licensed git tools for Logix that split L5X into diffable files

ra-logix-designer-vcs-custom-tools: l5xplode explode/implode turns L5X into a tree of XML and text files and back; l5xgit adds l5x2acd, commit, difftool and restoreacd. Building needs .NET 10 SDK. ACD operations need Studio 5000 plus the Logix Designer SDK; V38+ with SDK 2.2+ is recommended for encoded content. The output folder carries a schema_version in RSLogix5000Content/export-options.yaml. Key warning: encoded (source-protected) content changes on every export, so git shows changes when nothing was edited. Projects that do not verify cannot be converted.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/RockwellAutomation/ra-logix-designer-vcs-custom-tools))
- Denetim: kritik, ayrıca doğrulanmadı

### 10. FactoryTalk View ME .MER and .APA are OLE compound files with a readable version stream; .RSS is also reported as OLE

ab_versions_rs source opens the file with the Rust cfb crate and reads stream /VERSION_INFORMATION, which must be 3 bytes: byte 1 is major, byte 2 is minor. The author calls APA support untested. Community statistics also show CFB for APA (streams AppFile, HMIServer, TargetPlatform, FTSPHasPwd) and for about 30% of .RSS samples. Magic: D0 CF 11 E0 A1 B1 1A E1. Do not bundle ab_versions_rs, because its README says it can also strip protection; write a small read-only probe on a CFB library that reports version and 'protected'. I found no open parser for RSS ladder content.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/Vadoola/ab_versions_rs/main/src/lib.rs))
- Denetim: ayrıca doğrulanmadı

### 11. Schneider .smbp (M221) appears to be plain UTF-8 XML holding both ladder and IL, making it an easy early diff and render target

A public sample (project version 1.6.0.0) starts with a BOM and XML declaration, root ProjectDescriptor. Under SoftwareConfiguration/Pous/ProgramOrganizationUnits/Rungs/RungEntity each rung has LadderElements/LadderEntity (ElementType, Descriptor such as %I0.4, Symbol, Row, Column) and InstructionLines/InstructionLineEntity. HardwareConfiguration names the CPU reference. Grid coordinates are in the file, so ladder can be drawn directly. Only one old sample was seen; newer versions and password-protected projects are unverified.

- Kanıt: topluluk ([kaynak](https://gist.github.com/sbose78/92fb68d496fda1922bd60ac364dc5f63))
- Denetim: kritik, ayrıca doğrulanmadı

### 12. For Control Expert, keep .STU/.STA as the backup and use .XEF as the diff source

Schneider FAQ: STU is the working file and cannot move between software versions. STA is an archive about 50 times smaller, created only after the project is generated, and is forward compatible. XEF is an XML source export without global DTM configuration. ZEF adds the DTM configuration. The FAQ says export carries unprotected information and only references protected DFB types. Community statistics show Unity-style STU files as ZIP with 22-40 entries such as ASPROG.db, IOScreen.db and a BinAppli folder. The STA and ZEF containers were not confirmed. No public XEF schema or open parser was found.

- Kanıt: üretici belgesi ([kaynak](https://www.se.com/us/en/faqs/FAQ000259996/))
- Denetim: kritik, ayrıca doğrulanmadı

### 13. Omron .cxp is a compressed binary with the same content as the text file .cxt

Omron Europe knowledge base: CXT is a text format readable by CX-Programmer and other tools; CXP holds the same contents as a compressed binary. Best practice is to keep both: CXP as the original and CXT as the diff source. Neither the compression method nor the CXT grammar is documented publicly as far as I found, so a parser must be written from own sample files.

- Kanıt: üretici belgesi ([kaynak](https://automation-knowledge-base.omron.eu/support/solutions/articles/103000351825-what-is-the-difference-between-files-with-the-extension-cxt-and-cxp-that-can-be-converted-using-the))
- Denetim: ayrıca doğrulanmadı

### 14. Sysmac Studio has official Git support, but it is a paid option and uses a project folder rather than .smc2

Manual W589 (rev. 05, July 2023): needs the Team Development Option licence (SYSMAC-TA4xxL), Git and TortoiseGit. Applies to controllers of unit version 1.16 or later. Line endings must be 'checkout as-is, commit as-is'. Not versioned: communications settings, trace results, watch data and some display settings. Projects live under a fixed version-control root with Document and Lib folders. The internal container of .smc2 is not documented; claims of ZIP plus XML come only from weak sources. A commercial product (Copia) renders ladder, ST, variables and data types from .smc2/.csm2 for V1.26-V1.64, so extraction is feasible.

- Kanıt: üretici belgesi ([kaynak](https://files.omron.eu/downloads/latest/manual/en/w589_project_version_control_function_operation_manual_en.pdf))
- Denetim: kritik, ayrıca doğrulanmadı

### 15. Mitsubishi .gx3 is an extractable archive with internal ladder databases, and an active Apache-2.0 reader exists

purinzan/gx3-cli-mcp 0.4.1 (2026-12-21), Python 3.10+, read-only. It extracts .gx3 to a SHA-256-named cache, needs 7-Zip for 7z-style files, and reads ladder from databases such as 001_LDDB.db plus device comments. It offers rung text, SVG export, HTML report, diff and semantic-diff. Encrypted containers are not opened. Function-block pins, statements and notes are missing from the SVG, and not every GX Works3 version or CPU is guaranteed. The database engine is not stated. Community statistics: .gxw (GX Works2) is 99% OLE/CFB; about 30% of .gtx files begin with ASCII 'GT'. No open parser was found for .gxw or .gtx.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/purinzan/gx3-cli-mcp))
- Denetim: kritik, ayrıca doğrulanmadı

### 16. Delta, FATEK, LS and older Siemens files must be treated as opaque; only signatures are available for identification

File-statistics site, unverified against real projects: .dvp begins 57 01 01 00 00 00 00 00 (80%); .dpa begins 42 4D 0E 00 00 00 50 44 41 42 36 ('BM....PDAB6', 50%); .pdw begins 'Fatek WinProladder, File Format 1' (70%); .xpd begins 0D 0D and contains 'LSIS XPBUILDERb' (20%); .mwp is binary containing 'R04.00'. For .isp no reliable signature was found (40% begin with eight zero bytes). No data for .xgwx, .fpj, .dup, .vdz. LS XG5000 exports variables to CSV and has its own project compare. No open parser or full text export was found for any of these. .psb is reported as restorable only to the same panel type. Offer blob history, hash, metadata and attached vendor exports; do not promise logic diff.

- Kanıt: topluluk ([kaynak](https://filext.com/file-extension/DVP))
- Denetim: kritik, ayrıca doğrulanmadı

### 17. Weintek has six project extensions; .cxob is reportedly a gzip tar, and this vendor's extractor once had a path-traversal flaw

Editable: .emtp and .cmtp. Portable compressed: .ecmp and .ccmp, which also carry imported tags and custom graphics that the uncompressed file can lose on another PC. Compiled: .exob and .cxob. The tar.gz statement for .cxob comes from a search excerpt of a security vendor's article that I could not open. CISA ICSA-23-045-01 (CVE-2023-0104): decompiling a malicious project allowed ZipSlip path traversal; fixed in EasyBuilder Pro 6.07.02.480 and 6.08.01.350. OTCenter's own unpackers must reject absolute paths, '..', links, and excessive entry counts or ratios. The contents of .emtp/.cmtp are undocumented.

- Kanıt: üretici belgesi ([kaynak](https://www.cisa.gov/news-events/ics-advisories/icsa-23-045-01))
- Denetim: kritik, ayrıca doğrulanmadı

### 18. CODESYS .project is one compressed file; readable alternatives are .export XML, PLCopen XML or the licensed File-Based Storage

The CODESYS whitepaper describes the classic project as a single compressed file. Community statistics show ZIP with pairs of GUID.meta and GUID.object entries, whose contents are not documented. File-Based Storage 1.1.0.0 (25-26 Nov 2026) stores a folder tree with ST as plain text, metadata as JSON and other objects as XML; it needs V3.5 SP22 and a Professional Developer Edition licence (read-only opening without one since 1.0). ABB documentation: native .export XML is fully compatible with the CODESYS project format, while PLCopen XML covers only a subset. A scripting interface allows headless export where the vendor IDE is installed. This applies to ABB Automation Builder, Schneider Machine Expert and Weintek CODESYS, but File-Based Storage support in those OEM tools is unverified.

- Kanıt: üretici belgesi ([kaynak](https://us.store.codesys.com/codesys-file-based-storage.html))
- Denetim: kritik, ayrıca doğrulanmadı

### 19. IEC 61131-10 is a useful interchange format but not a universal backup format

IEC 61131-10:2019, edition 1.0, published 2019-04-24, stability date 2028. Covers configuration, data types and POUs in IL, ST, LD, FBD and SFC, with the XSD in Annex A. According to PLCopen excerpts it is not compatible with the earlier TC6 XML 2.01, so a parser needs both schemas. ABB/CODESYS documentation says 100% compatibility is not guaranteed. I found no evidence of PLCopen XML project export for Delta ISPSoft, GX Works3 or XG5000. For Sysmac Studio there is only one user report of an extra add-on.

- Kanıt: üretici belgesi ([kaynak](https://webstore.iec.ch/en/publication/33034))
- Denetim: ayrıca doğrulanmadı

### 20. Parsers for ladder exist, but I found no open-source L5X or SimaticML ladder renderer ready to embed

Rust crate l5x 0.6.0 (2026-03-09, repository radevgit/plc, MIT) parses RLL rungs to an AST with branches and read/write tag references. Sibling crate plcviz draws structure and call graphs in SVG, not rungs. Python simaticml-decoder 0.3.0 (2026-12-27) turns V21 LAD/FBD XML into readable SCL plus JSON; it does not decode SD, GRAPH or STL and its licence field is empty (check the LICENSE file). gx3-cli-mcp draws Mitsubishi rungs. A search excerpt describes Schematex as an AGPL-3.0 text-to-SVG renderer that includes ladder; the pages I opened did not state the licence or any PLC import. Plan one internal rung model with a single SVG renderer, fed by L5X, SimaticML/SD, SMBP and GX3 adapters.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://docs.rs/crate/l5x/latest))
- Denetim: kritik, ayrıca doğrulanmadı

### 21. The leading git-for-PLC product lists none of Delta, Mitsubishi, FATEK, LS or Weintek

Copia's support page lists rendering or diff for Rockwell (RSLogix 500, Logix v16-v38, PanelView change detection), Siemens STEP 7 and TIA v14 SP1-v21, Schneider Unity/Control Expert/Machine Expert, Omron Sysmac v1.26-v1.64, CODESYS 3.5 SP11-21, Beckhoff, B&R, ABB Automation Builder v2.5, Lenze and WAGO. Other devices get FTP or scripted backup with a line diff for text and a changed flag for binary. This supports the product's gap claim, and also shows that a 'binary changed' flag is an accepted minimum. I could not find a comparable support list for octoplant.

- Kanıt: üretici belgesi ([kaynak](https://docs.copia.io/docs/overview/supported-vendors-and-device-types))
- Denetim: ayrıca doğrulanmadı

### 22. The Git LFS pointer format is simple enough to generate directly, so an own blob store can stay LFS-compatible

Pointer: UTF-8, under 1024 bytes, 'version' line first (https://git-lfs.github.com/spec/v1), then sorted keys including 'oid sha256:<hex>' and 'size <bytes>', LF line endings, exactly one valid encoding. Local layout: lfs/objects/ab/cd/<oid>. Only SHA-256 is defined. Latest git-lfs is 3.8.1 (22 Oct 2026, fixes four CVEs). Design inference: a store using this layout and these pointers gives deduplication, integrity checks and streaming without needing the git-lfs program, while a normal git client with LFS can still work with the repository. LFS deduplicates whole files only, with no delta between versions.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://raw.githubusercontent.com/git-lfs/git-lfs/main/docs/spec.md))
- Denetim: kritik, ayrıca doğrulanmadı

### 23. Compressed containers defeat git delta compression; storing contents uncompressed helped in measured cases, but only for ZIP

ReZipDoc (Java 8+, GPL-3.0) repacks ZIP without compression in a clean filter. Its author reports a repository of 280 Simulink files and over 3,000 commits shrinking from 281 MB to 156 MB, but only about 10% gain for PowerPoint files full of images. Repacking does not guarantee the original bytes. Git's textconv is one-way for display and is never used in patches; cachetextconv caches results per blob; '-delta' disables delta attempts for already compressed files. Conclusion: do not use clean/smudge on vendor files. Unpack into a separate derived tree for diffs and keep the raw file untouched.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/hoijui/ReZipDoc))
- Denetim: kritik, ayrıca doğrulanmadı

### 24. The practical embedded choices are the git program or libgit2 2.0; gitoxide and pure-JS options have gaps

libgit2 2.0.0 (19 Dec 2026): stable SHA-256 and reftable support, breaking API; GPLv2 with linking exception. Security releases 1.9.8 and 1.8.8 (15 Dec 2026) fix checkout and apply writing outside the work tree through symlinks. git2-rs 0.22.0 (2026-12-20, MIT/Apache-2.0) requires libgit2 2.0.0. LibGit2Sharp 0.32.0 (23 Jul 2026) bundles 1.8.6, so it lacks those later fixes. gix 0.91.0 (2026-11-22): commits, status and blob/tree merge work, but push, checkout/reset orchestration and pack delta compression are missing. isomorphic-git 1.47.0 (MIT): pure JS, two volunteer maintainers; README does not mention SSH, LFS or gc. simple-git 4.3.0 (MIT) wraps an installed git. go-git 5.19.5 stable, v6 still beta. Git for Windows 2.56.1.2 (30 Nov 2026) ships a MinGit zip suited to bundling.

- Kanıt: kaynak kod / proje sayfası ([kaynak](https://github.com/libgit2/libgit2/releases))
- Denetim: kritik, ayrıca doğrulanmadı

### 25. Create SHA-1 git repositories for now, set explicitly, and rely on own SHA-256 blob hashes for integrity

Git's breaking-changes document (latest documented version 2.98.0) says Git 3.0 will default new repositories to SHA-256 and reftable, with no release date, and there is no plan to drop SHA-1. Existing repositories are unaffected. Secondary sources say GitHub did not support SHA-256 repositories in early 2026. If an updated git binary changed the default silently, remotes and older libraries could fail, so pass --object-format=sha1 at init and store the object format in configuration.

- Kanıt: üretici belgesi ([kaynak](https://git-scm.com/docs/BreakingChanges))
- Denetim: ayrıca doğrulanmadı

## Öneriler

- Use two layers per device. Layer 1: byte-exact originals in a SHA-256 content-addressed store using the Git LFS directory layout. Layer 2: a git repository holding manifest.json, LFS-format pointers and a derived/ folder with normalised text. Restore only ever uses layer 1.
- Manifest fields: device ID, vendor, model, firmware, source (device upload, IDE file or manual import), original file name, size, SHA-256, detected container, tool and version, protection state, extractor name and version, and a separate semantic hash of the derived text.
- Show two separate signals: 'file changed' (raw hash) and 'logic changed' (semantic hash). When no extractor exists, show 'logic comparison not available' rather than guessing.
- Detect formats by content before extension: PK for ZIP, D0CF11E0 for CFB, 'SQLite format 3' for SQLite, 1F8B for gzip, 377ABCAF271C for 7z, XML declaration for XML. Treat the vendor-specific signatures as provisional until tested on real files.
- Normalise deterministically: sort ZIP entries by path and ignore timestamps; canonicalise XML with fixed encoding, line endings and attribute order; mask volatile fields such as export dates and tool versions; replace Rockwell encoded content with a 'protected' marker and leave it out of the semantic hash. Version the normaliser so upgrades do not look like plant changes.
- Build diff support in this order: L5X, SMBP, SimaticML/SCL/SD, CXT, XEF, PLCopen XML and CODESYS .export. Then add GX3 and ACD through isolated read-only helpers. Leave Delta, FATEK, LS and Weintek at blob history plus attached vendor exports until sample files prove more is possible.
- Implement one neutral rung model (series/parallel tree, instructions, operands, comments) with one SVG renderer and side-by-side colouring. Do not depend on any existing ladder renderer.
- Make TIA Openness, the Logix Designer SDK and CODESYS scripting optional helpers that run only on a Windows PC where the customer already has the licensed vendor software. The core product must work without them.
- For git operations, start by calling a bundled, pinned git program (MinGit on Windows, system git on Linux) behind a small interface. If the backend is Rust, git2-rs 0.22.0 is the library alternative. Avoid LibGit2Sharp until it bundles a patched libgit2, and avoid gitoxide as the only engine while push is missing.
- Mark binary originals with '-delta -diff -merge -text' and set line endings to as-is for all vendor folders. Omron's manual requires as-is line endings for its own git feature.
- Prefer one repository per device or line over one for the whole plant, so that history, permissions and retention stay manageable. Allow pruning of old blobs under a retention rule without rewriting git history.
- Keep SD/CF card and disk images out of git and LFS. Use a chunk-deduplicating backup repository such as restic 0.20.0 or Kopia 0.23.1 and store only the snapshot ID in the manifest.
- Run every unpacker in a restricted process with path-traversal, link, size and entry-count checks, because project files are untrusted input.
- Do not ship components that contain protection-removal functions, such as ab_versions_rs. Only detect and display 'protected'.
- Create generated test fixtures for each format and ask for owner-donated sample projects early. Correct parsing cannot be proven by simulation alone.

## Açık sorular

- What are the real container and contents of .smc2, .isp, .xgwx, .fpj, .emtp/.cmtp, .exob, .vdz, .sta, .zef, .projectarchive and .dup? No trustworthy source was found; real sample files are needed.
- Is the database inside .gx3 (001_LDDB.db) SQLite, and does the layout stay stable across GX Works3 versions and CPU families?
- Can GX Works3, ISPSoft/DIADesigner, XG5000, WinProladder or EasyBuilder Pro export a complete program as text or PLCopen XML? I found no confirmation.
- Does Sysmac Studio officially export IEC 61131-10 XML, from which version, and under which licence? Only one user report was found.
- Is .smbp still plain XML in current Machine Expert - Basic versions, and how does it look when the project is password protected?
- How does acd-tools behave with source-protected routines and firmware 36-38? The README does not say; it must report 'protected' and nothing more.
- Do ABB Automation Builder, Schneider Machine Expert and Weintek CODESYS packages accept CODESYS File-Based Storage 1.x, which needs V3.5 SP22?
- Does TIA V21 SD export work for blocks that do not compile? Siemens help and a community project disagree.
- Does LibGit2Sharp or simple-git have a release with the December 2026 libgit2 or git fixes? Recheck before choosing the stack.
- Which licences apply to simaticml-decoder and Schematex? The licence files must be read before use in an AGPL-3.0 product.
- Which remote git servers will customers use, and do they accept LFS objects? This decides whether blobs are pushed over LFS or copied separately to NAS or cloud.
