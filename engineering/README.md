# Scripts for the engineering computer

Some controllers and panels give their program only to the maker's own software. These scripts start that software on the computer where it is installed. The bridge of OTCenter runs them. How to set them up, with the exact line for each: [docs/muhendislik-bilgisayari.md](../docs/muhendislik-bilgisayari.md) (Turkish). Every script also has its line in its head.

**None of them has been run with the maker's software or a real device yet.** They follow the documents named in their heads and were stepped through with hand-written stand-ins only.

## The contract

- Files are read from and written to `{folder}`. A reading script finds it empty, a loading script finds the version there, an exporting script turns `{project}` into readable files.
- User name and password come only as `OTC_USER` and `OTC_PASSWORD`, never on a command line.
- Exit codes: 0 done, 3 protected, 4 no answer, 5 password refused, 6 the script refused or gave up beforehand, any other number a failure. 3, 4, 5 and 6 also promise that nothing was written to the device. The last line of the output is shown to people, also after a success.
- Scratch folders in the temporary folder begin with `otc-`. The bridge removes what a script that was cut off has left there two days ago, except `otc-before-*`, which holds the program that was in the device before a load.
- No script gets around a password, a protection or a lock. None is for safety controllers. What cannot be checked is refused.

## The bench switch

A script that loads refuses until `--tried-on-spare` or `-TriedOnSpare` stands at the end of its line. The first try needs the switch too: use the line only with a spare device on the bench until everything went well there. No script sends a start command, but a device can start by itself.

## Files

| File | What it does |
|---|---|
| `siemens/siemens-tia-read.cs` | Reads S7-1200/1500 stations, exports projects, compares (TIA Portal Openness) |
| `siemens/siemens-tia-download.cs` | **Loads** the software of an S7-1200/1500 |
| `siemens/siemens-tia-common.cs`, `siemens-tia-portal.cs`, `siemens-tia-build.ps1` | Shared code; builds both programs for your TIA Portal |
| `siemens/siemens-sat-read.cs` | Backs up a CPU or a panel (SIMATIC Automation Tool SDK) |
| `siemens/siemens-sat-restore.cs` | **Loads** such a backup |
| `siemens/siemens-sat-common.cs`, `siemens-sat.csproj` | Shared code; project file for both programs |
| `siemens/siemens-step7-read.ps1` | Reads S7-300/400 blocks, exports STEP 7 V5 projects |
| `rockwell/rockwell-logix-read.py`, `rockwell_logix_common.py` | Reads and exports ControlLogix and CompactLogix; shared code |
| `rockwell/rockwell-logix-load.py` | **Loads** a ControlLogix or CompactLogix |
| `rockwell/rockwell-rslogix500-read.ps1`, `rockwell-rslogix500-common.ps1` | Reads and exports SLC 500 and MicroLogix; shared code |
| `rockwell/rockwell-rslogix500-load.ps1` | **Loads** an SLC 500 or MicroLogix |
| `schneider/control-expert-read.ps1` | Reads and exports M340, M580, Premium, Quantum |
| `schneider/unity-loader-read.ps1`, `m221-read.ps1` | Reads M340, M580, Momentum; reads M221 over USB |
| `mitsubishi/got-read.ps1`, `got-common.ps1` | Reads GOT2000 and GOT SIMPLE panels; shared code |
| `mitsubishi/got-load.ps1` | **Loads** such a panel |
| `codesys/run-codesys.ps1`, `codesys_read.py` | Starts CODESYS V3.5 with a script; reads the stored source, exports projects |
| `codesys/codesys_load.py` | **Loads** a CODESYS V3.5 application |
| `codesys/codesys23-export.ps1` | Exports CODESYS V2.3 projects |
