# STEP 7 V5.x (S7-300, S7-400): reads the blocks of a CPU into a copy of its project, or exports a project as text.
#
#   needs   STEP 7 V5.5 to V5.7 with its licence, the 32-bit Windows PowerShell 5.1, a user who is signed in to Windows (not a
#           service), the PG/PC interface set in STEP 7; to read a CPU also its project
#   source  the description of the interface by Siemens, patent application DE19853967A1, chapters 4.1 to 5.4.4
#           https://patents.google.com/patent/DE19853967A1/de
#           README of STEP 7 V5.7 SP1, 6.24 "Command Interface" (32 bit only, VerbLogFile, warning about scripts)
#           https://cache.industry.siemens.com/dl/files/095/109814095/att_1118694/v1/STEP_7_V5_7_SP1_README.pdf
#           opening a project by its path and the repeated GenerateSource are known only from open source programs:
#           https://github.com/t-w/s7cli and https://github.com/happyfeilv/step7-classic-mcp-hardened (no code was copied)
#
#   otcenter-bridge tool add "STEP 7 read Line1" --for read --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\siemens\siemens-step7-read.ps1" -Action upload -Project D:\Projects\Line1\Line1.s7p -Program "S7 Program(1)" -Device "{address}" -OnlyFor 192.0.2.10 -Out "{folder}"
#   otcenter-bridge tool add "STEP 7 text" --for export --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\siemens\siemens-step7-read.ps1" -Action export -Project "{project}" -Out "{folder}"
#
# Not run with the maker's software yet.
#
# STEP 7 connects to the CPU that the project and the PG/PC interface name; no documented call takes an address. So one line
# belongs to one CPU: -OnlyFor is the address of the CPU of this project, and for a device with another one nothing is done.
# upload leaves project.zip (the copy of the project with the blocks of the CPU), text\, online-blocks.txt and offline-only.txt
#   (blocks that only the project has; they stay in project.zip, but are not in text\). The hardware configuration is that of the project, not of the CPU.
# export leaves text\<program>\*.awl, symbols.sdf and text\<station>.cfg. Both leave protected.txt and not-exported.txt if needed.
# Only a copy of the project is opened. The mode of the CPU is not changed. A CPU with a password cannot be read: the interface
# has no documented call for it. When the time limit of the bridge ends a run, the copy may stay in the project list of STEP 7.
# Ends with 0 done, 3 protected, else failed; no source names the error of a CPU that does not answer.
param([string]$Action, [string]$Project, [string]$Program, [string]$Device, [string]$OnlyFor, [string]$Out)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false) } catch { }
Set-StrictMode -Version 2

$ExitFailed = 1; $ExitUsage = 2; $ExitProtected = 3

class ToolStop : System.Exception {
    [int]$Code
    ToolStop([int]$code, [string]$text) : base($text) { $this.Code = $code }
}
function Stop-Tool([int]$Code, [string]$Text) { throw [ToolStop]::new($Code, $Text) }

# One line on stderr, and the exit code.
function Complete-Failure($Record) {
    $inner = $Record.Exception
    while ($inner -and $inner -isnot [ToolStop] -and $inner.InnerException) { $inner = $inner.InnerException }
    $text = ($inner.Message -replace '\s+', ' ').Trim()
    $code = $ExitFailed
    if ($inner -is [ToolStop]) { $code = $inner.Code }
    elseif ($inner -is [Runtime.InteropServices.COMException] -and $text -match 'password|kennwort|protection level|schutzstufe') { $code = $ExitProtected; $text = "protected: $text" }
    [Console]::Error.WriteLine($text)
    exit $code
}

# The numbers of the constants (S7OverwriteAll, S7BlockContainer, ...) are read from the type library of the installed STEP 7
# by their name. The sources name them, but give no numbers that hold for every version.
if (-not ('OtcTypeLib' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;
public static class OtcTypeLib
{
    [ComImport, Guid("00020400-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface IDispatchInfo
    {
        [PreserveSig] int GetTypeInfoCount(out int count);
        [PreserveSig] int GetTypeInfo(int index, int lcid, out ITypeInfo info);
    }
    public static int Constant(object com, string name)
    {
        ITypeInfo own; int hr = ((IDispatchInfo)com).GetTypeInfo(0, 0, out own);
        if (hr != 0) Marshal.ThrowExceptionForHR(hr);
        ITypeLib library; int position;
        own.GetContainingTypeLib(out library, out position);
        for (int i = 0; i < library.GetTypeInfoCount(); i++)
        {
            System.Runtime.InteropServices.ComTypes.TYPEKIND kind; library.GetTypeInfoType(i, out kind);
            if (kind != System.Runtime.InteropServices.ComTypes.TYPEKIND.TKIND_ENUM) continue;
            ITypeInfo info; library.GetTypeInfo(i, out info);
            IntPtr p; info.GetTypeAttr(out p);
            int count = ((System.Runtime.InteropServices.ComTypes.TYPEATTR)Marshal.PtrToStructure(p, typeof(System.Runtime.InteropServices.ComTypes.TYPEATTR))).cVars;
            info.ReleaseTypeAttr(p);
            for (int v = 0; v < count; v++)
            {
                IntPtr q; info.GetVarDesc(v, out q);
                System.Runtime.InteropServices.ComTypes.VARDESC var = (System.Runtime.InteropServices.ComTypes.VARDESC)Marshal.PtrToStructure(q, typeof(System.Runtime.InteropServices.ComTypes.VARDESC));
                string[] names = new string[1]; int got; info.GetNames(var.memid, names, 1, out got);
                object value = got == 1 && names[0] == name ? Marshal.GetObjectForNativeVariant(var.desc.lpvarValue) : null;
                info.ReleaseVarDesc(q);
                if (value != null) return Convert.ToInt32(value);
            }
        }
        throw new InvalidOperationException("the type library of this STEP 7 has no constant " + name);
    }
}
'@
}

function Assert-Surroundings {
    if ([IntPtr]::Size -ne 4) { Stop-Tool $ExitUsage 'the Command Interface of STEP 7 is 32-bit only: start this script with C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe' }
    if ([Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0) { Stop-Tool $ExitUsage 'STEP 7 needs a user who is signed in to Windows: this script was started by a service, where its editors hang' }
}

function Get-EmptyFolder([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path -PathType Container)) { Stop-Tool $ExitUsage "the output folder does not exist: $Path" }
    $full = (Resolve-Path -LiteralPath $Path).ProviderPath.TrimEnd('\')
    if (@(Get-ChildItem -LiteralPath $full -Force).Count -gt 0) { Stop-Tool $ExitUsage "the output folder is not empty: $full" }
    $full
}

# Opens a COPY of the project: opening registers a project in the list of STEP 7 and may write into its files, and an upload
# overwrites blocks. Takes a .s7p file, a folder that holds one, or a folder with the project.zip that this script leaves.
function Open-ProjectCopy([string]$File) {
    if (Test-Path -LiteralPath $File -PathType Container) {
        $inside = @(Get-ChildItem -LiteralPath $File -File | Where-Object { $_.Extension -eq '.s7p' -or $_.Name -eq 'project.zip' })
        if ($inside.Count -ne 1) { Stop-Tool $ExitUsage "the folder holds $($inside.Count) projects (.s7p, project.zip), exactly one is needed: $File" }
        $File = $inside[0].FullName
    }
    if (-not (Test-Path -LiteralPath $File -PathType Leaf)) { Stop-Tool $ExitUsage "no such project: $File" }
    $File = (Resolve-Path -LiteralPath $File).ProviderPath
    $scratch = $script:Scratch = Join-Path ([IO.Path]::GetTempPath()) ('otcs7' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
    if ([IO.Path]::GetExtension($File) -eq '.zip') {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory($File, $scratch)
        $inside = @(Get-ChildItem -LiteralPath $scratch -Filter '*.s7p' -File)
        if ($inside.Count -ne 1) { Stop-Tool $ExitUsage 'project.zip holds no .s7p file' }
        $File = $inside[0].FullName
    }
    elseif ([IO.Path]::GetExtension($File) -eq '.s7p') { Copy-Item -LiteralPath (Split-Path -Parent $File) -Destination $scratch -Recurse -Force }
    else { Stop-Tool $ExitUsage "not a project of STEP 7 V5.x: $File" }
    try { $simatic = New-Object -ComObject 'Simatic.Simatic' }
    catch { Stop-Tool $ExitFailed 'STEP 7 is not installed here, or its Command Interface is not registered (Simatic.Simatic)' }
    $simatic.UnattendedServerMode = $true
    $simatic.AutomaticSave = 1
    $simatic.VerbLogFile = Join-Path $scratch 'otc-verb.log'   # without it messages open a window
    [IO.File]::WriteAllText((Join-Path $scratch $Mark), $scratch)
    $opened = $simatic.Projects.Add((Join-Path $scratch (Split-Path -Leaf $File)), '', [OtcTypeLib]::Constant($simatic, 'S7Project'))
    if (-not $opened) { Stop-Tool $ExitFailed 'STEP 7 did not open the project' }
    # The copy has the name of the owner's project, and STEP 7 allows two projects of one name. Never go on with the wrong one.
    if (-not (Test-OwnCopy $opened)) { Stop-Tool $ExitFailed "STEP 7 opened another project of the same name ($($opened.LogPath)) instead of the copy; nothing was changed" }
    [pscustomobject]@{ Simatic = $simatic; Project = $opened; Folder = $scratch }
}

# LogPath of a project is the path of its folder (patent text, 5.1). A mark in the copy tells it from every other project,
# however the path is spelled.
$Mark = 'otc-copy-' + [Guid]::NewGuid().ToString('N') + '.txt'
$Scratch = $null
function Test-OwnCopy($Opened) {
    $path = [string]$Opened.LogPath
    if (-not $path) { return $false }
    if (Test-Path -LiteralPath $path -PathType Leaf) { $path = Split-Path -Parent $path }
    Test-Path -LiteralPath (Join-Path $path $Mark) -PathType Leaf
}

# Remove deletes the files of a project. It is called on the object of our own copy, never as Projects.Remove(name): the owner's
# project has the same name, and which of the two is then removed is undefined (patent text, 4.1).
function Close-ProjectCopy($Copy) {
    if ($Copy) {
        try { if (Test-OwnCopy $Copy.Project) { $Copy.Project.Remove() } }
        catch { Write-Output ('note: the copy stays in the project list of STEP 7: ' + $_.Exception.Message) }
        foreach ($o in $Copy.Project, $Copy.Simatic) { if ([Runtime.InteropServices.Marshal]::IsComObject($o)) { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($o) } }
        [GC]::Collect(); [GC]::WaitForPendingFinalizers()
    }
    if ($script:Scratch -and (Test-Path -LiteralPath $script:Scratch)) { Remove-Item -LiteralPath $script:Scratch -Recurse -Force -ErrorAction SilentlyContinue }
}

function Get-Program($Copy, [string]$Name) {
    $programs = $Copy.Project.Programs            # a variable of its own, as Siemens recommends for .NET
    $all = @(foreach ($p in $programs) { $p })
    $found = @($all | Where-Object { -not $Name -or $_.Name -eq $Name })
    if ($found.Count -eq 0) { Stop-Tool $ExitUsage "the project has no program '$Name'; it has: $(@($all | ForEach-Object { $_.Name }) -join ', ')" }
    $found
}

function Get-Container($Copy, $Under, [string]$Kind) {
    $type = [OtcTypeLib]::Constant($Copy.Simatic, $Kind)
    $containers = $Under.Next
    foreach ($c in $containers) { if ([int]$c.ConcreteType -eq $type) { return $c } }
    $null
}

function ConvertTo-FileName([string]$Name) {
    $result = $Name
    foreach ($c in [IO.Path]::GetInvalidFileNameChars()) { $result = $result.Replace([string]$c, ('%{0:X2}' -f [int]$c)) }
    $result.TrimEnd('.', ' ')
}

function Write-Lines([string]$File, $Lines) {
    [IO.File]::WriteAllText($File, ((@($Lines) -join "`r`n") + "`r`n"), (New-Object Text.UTF8Encoding($false)))
}

# Sources of the blocks, the symbol table and the stations. A block that is protected or has no source is written down.
# Only: the names of the blocks in the CPU; without it all blocks of the project.
function Export-Text($Copy, $Programs, [string]$Folder, $Only) {
    $overwrite = [OtcTypeLib]::Constant($Copy.Simatic, 'S7GSFDoOverwrite')
    $skip = @(foreach ($k in 'S7SDB', 'S7SDBs', 'S7VAT', 'S7SFC', 'S7SFB') { [OtcTypeLib]::Constant($Copy.Simatic, $k) })
    $protected = @(); $missed = @(); $failed = @(); $count = 0
    foreach ($p in $Programs) {
        $target = $first = Join-Path $Folder (ConvertTo-FileName $p.Name)
        for ($n = 2; Test-Path -LiteralPath $target; $n++) { $target = "$first ($n)" }     # two stations may have programs of one name
        New-Item -ItemType Directory -Path $target | Out-Null
        $container = Get-Container $Copy $p 'S7BlockContainer'
        if ($container) {
            $blocks = $container.Next
            foreach ($b in $blocks) {
                $name = [string]$b.Name
                if ($Only -and $Only -notcontains $name) { continue }
                # System data, variable tables and the headers of system functions have no source.
                if ($skip -contains [int]$b.ConcreteType) { $missed += "$($p.Name)`t$name`tno source for this kind of block"; continue }
                $hidden = $false
                try { $hidden = [bool]$b.KnowHowProtection -or [bool]$b.IsEncrypted } catch { }   # not every kind has these properties
                if ($hidden) { $protected += "$($p.Name)`t$name"; continue }
                $file = Join-Path $target ((ConvertTo-FileName $name) + '.awl')
                $problem = 'no file was written'
                for ($try = 1; $try -le 4 -and -not (Test-Path -LiteralPath $file); $try++) {
                    # The first call for a block is known to fail once while the editor starts.
                    try { $b.GenerateSource($file, $overwrite) } catch { $problem = $_.Exception.Message -replace '\s+', ' '; Start-Sleep -Milliseconds 500 }
                }
                if (Test-Path -LiteralPath $file) { $count++ } else { $failed += "$name $problem"; $missed += "$($p.Name)`t$name`t$problem" }
            }
        }
        try { $p.SymbolTable.Export((Join-Path $target 'symbols.sdf')) }
        catch { $missed += "$($p.Name)`tsymbol table`t$($_.Exception.Message -replace '\s+', ' ')" }
    }
    $stations = $Copy.Project.Stations
    foreach ($s in $stations) {
        try { $s.Export((Join-Path $Folder ((ConvertTo-FileName $s.Name) + '.cfg'))) }
        catch { $missed += "station`t$($s.Name)`t$($_.Exception.Message -replace '\s+', ' ')" }
    }
    [pscustomobject]@{ Count = $count; Protected = $protected; Missed = $missed; Failed = $failed }
}

$copy = $null
try {
    if ($args.Count) { Stop-Tool $ExitUsage "unexpected argument: $($args[0])" }
    if ($Action -cne 'upload' -and $Action -cne 'export') { Stop-Tool $ExitUsage '-Action is upload or export' }
    if (-not $Project -or -not $Out) { Stop-Tool $ExitUsage '-Project and -Out are needed' }
    if ($Action -eq 'upload') {
        if (-not $Program) { Stop-Tool $ExitUsage '-Program is missing: name the program under the CPU' }
        if (-not $Device -or -not $OnlyFor) { Stop-Tool $ExitUsage '-Device "{address}" and -OnlyFor <address of the CPU of this project> are needed' }
        if ($Device -cne $OnlyFor) { Stop-Tool $ExitUsage "refused: this line reads the CPU at $OnlyFor, not the device at $Device" }
    }
    Assert-Surroundings
    $target = Get-EmptyFolder $Out
    $copy = Open-ProjectCopy $Project
    $programs = @(Get-Program $copy $Program)
    $read = ''; $names = $null

    if ($Action -eq 'upload') {
        if ($programs.Count -ne 1) { Stop-Tool $ExitUsage "the project has $($programs.Count) programs with the name '$Program'" }
        if (-not $programs[0].Module) { Stop-Tool $ExitUsage "the program '$Program' does not lie under a CPU, so it has no connection" }
        $online = $programs[0].OnlineBlocks
        $names = @(foreach ($b in $online) { [string]$b.Name })
        if ($names.Count -eq 0) { Stop-Tool $ExitFailed 'the CPU reported no blocks: check the PG/PC interface, the address in the project and the protection level of the CPU' }
        $online.Upload([OtcTypeLib]::Constant($copy.Simatic, 'S7OverwriteAll'))
        $container = Get-Container $copy $programs[0] 'S7BlockContainer'
        if (-not $container) { Stop-Tool $ExitFailed 'the program in the project has no folder for blocks' }
        $blocks = $container.Next
        $offline = @(foreach ($b in $blocks) { [string]$b.Name })
        Write-Lines (Join-Path $target 'online-blocks.txt') ($names | Sort-Object)
        Write-Lines (Join-Path $target 'offline-only.txt') ($offline | Where-Object { $names -notcontains $_ } | Sort-Object)
        # System functions (SFC, SFB) belong to the CPU and need not arrive; system data has other names in a project.
        $lost = @($names | Where-Object { $offline -notcontains $_ -and $_ -notmatch '^(SFC|SFB|SDB)' })
        if ($lost.Count -gt 0) { Stop-Tool $ExitFailed "blocks of the CPU did not arrive in the project: $($lost -join ', ')" }
        $read = "$($names.Count) blocks read from the CPU; "
    }

    $text = Join-Path $target 'text'
    New-Item -ItemType Directory -Path $text | Out-Null
    $result = Export-Text $copy $programs $text $names
    if ($result.Protected.Count) { Write-Lines (Join-Path $target 'protected.txt') $result.Protected }
    if ($result.Missed.Count) { Write-Lines (Join-Path $target 'not-exported.txt') $result.Missed }

    if ($Action -eq 'upload') {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $still = Join-Path ([IO.Path]::GetTempPath()) ('otcs7z' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
        try {
            Copy-Item -LiteralPath $copy.Folder -Destination $still -Recurse -Force     # STEP 7 keeps files of the copy open
            Remove-Item -LiteralPath (Join-Path $still $Mark), (Join-Path $still 'otc-verb.log') -Force -ErrorAction SilentlyContinue
            [IO.Compression.ZipFile]::CreateFromDirectory($still, (Join-Path $target 'project.zip'))
        }
        finally { if (Test-Path -LiteralPath $still) { Remove-Item -LiteralPath $still -Recurse -Force -ErrorAction SilentlyContinue } }
    }
    elseif ($result.Count -eq 0) {
        if ($result.Protected.Count -and -not $result.Failed.Count) { Stop-Tool $ExitProtected 'protected: no block of the project has a source that may be read' }
        Stop-Tool $ExitFailed "no block of the project gave a source (first: $(if ($result.Failed.Count) { $result.Failed[0] } else { 'it has none that may have one' }))"
    }
    Close-ProjectCopy $copy
    Write-Output "${read}sources $($result.Count), protected $($result.Protected.Count), without source $($result.Missed.Count)"
    exit 0
}
catch {
    $record = $_
    try { Close-ProjectCopy $copy } catch { }
    Complete-Failure $record
}
