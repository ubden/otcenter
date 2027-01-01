# Helpers shared by rockwell-rslogix500-read.ps1 and rockwell-rslogix500-load.ps1. It is no tool of its own.
#
# Needs   Windows PowerShell 5.1; the software, the versions and the source page are named in the two main files.
#
# Not run with the maker's software yet.

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false) } catch { }     # what otcenter-bridge reads
Set-StrictMode -Version 2

# The numbers otcenter-bridge knows. 3, 4 and 6 also promise that nothing was written.
$script:ExitFailed = 1; $script:ExitProtected = 3; $script:ExitNoAnswer = 4
$script:Writes = $false        # set by the script that loads: then a plain failure before the load ends with 6
$script:Done = ''              # what was already done to the processor; then every failure ends with 1 and tells it

# Values of the enumerations as the manual prints them (pages 17, 29, 32, 48 and appendix B).
$script:UploadCurrent = 2      # lgxUploadCurrent
$script:GoOnlineAfter = 1      # lgxGoOnline
$script:GoOfflineAfter = 2     # lgxGoOffline
$script:NoDbAction = 0         # lgxNoAction

# Error numbers, only those of page 209 (appendix B). The second half of the list, pages 210 and 213, holds the numbers for "password",
# "not in Program mode", "faulted" and "no answer", and its three columns seem to be out of step by one row. So those numbers are not
# translated here: the line then carries the text of RSLogix itself and the number, and a password is recognised by the words of the text.
$script:KnownErrors = @{
    0x80040208 = 'the project has no communication settings'; 0x8004020D = 'the project does not fit the type of the processor'
    0x8004020E = 'communication problem'; 0x8004020F = 'the download failed'; 0x80040218 = 'RSLogix could not go online'; 0x8004021A = 'no connection to the processor'
    0x80040222 = 'not a valid .RSS file'; 0x8004023C = 'the data tables could not be uploaded'
    0x80040245 = 'automation is switched off in this RSLogix 500'; 0x8004024A = 'no activation (licence) found'
}
$script:NoAnswerErrors = @(0x8004020E, 0x8004021A)      # Comm_Problem, Cannot_Connect_To_Proc
$script:ProtectedErrors = @(0x80040239)                 # Incorrect_Class_Priv
$script:ProtectedWords = 'password|privilege|future access'      # the manual does not print the texts: unproven

class ToolStop : System.Exception {
    [int]$Code
    ToolStop([int]$code, [string]$text) : base($text) { $this.Code = $code }
}
function Stop-Tool([int]$Code, [string]$Text) { throw [ToolStop]::new($Code, $Text) }

# One line on stderr, and the exit code.
function Exit-With([int]$Code, [string]$Text) {
    # What was done stands first, because the bridge keeps only the beginning of a long line.
    if ($script:Done) { $Code = $script:ExitFailed; $Text = "$script:Done; $Text" }
    elseif ($script:Writes -and $Code -eq $script:ExitFailed) { $Code = 6; $Text = "nothing was written: $Text" }
    [Console]::Error.WriteLine($Text)
    exit $Code
}

function ConvertTo-Number([int]$Value) { [BitConverter]::ToUInt32([BitConverter]::GetBytes($Value), 0) }

function Complete-Failure($Record) {
    $own = $null; $number = [uint32]0
    for ($e = $Record.Exception; $e; $e = $e.InnerException) {
        if ($e -is [ToolStop]) { $own = $e; break }
        $n = ConvertTo-Number $e.HResult
        if (($n -shr 16) -eq 0x8004) { $number = $n }
        $last = $e
    }
    if ($own) { Exit-With $own.Code ($own.Message -replace '\s+', ' ') }
    $text = ($last.Message -replace '\s+', ' ').Trim()
    foreach ($known in $script:ProtectedErrors) {
        if ((ConvertTo-Number $known) -eq $number) { Exit-With $script:ExitProtected ('protected: the processor or the project asks for a password (0x{0:X8})' -f $number) }
    }
    if ($number -and $text -match $script:ProtectedWords) { Exit-With $script:ExitProtected ('protected: {0} (0x{1:X8})' -f $text, $number) }
    $code = $script:ExitFailed; $translated = $false
    foreach ($known in $script:NoAnswerErrors) { if ((ConvertTo-Number $known) -eq $number) { $code = $script:ExitNoAnswer } }
    foreach ($known in $script:KnownErrors.Keys) {
        if ((ConvertTo-Number $known) -eq $number) { $text = '{0} (0x{1:X8})' -f $script:KnownErrors[$known], $number; $translated = $true }
    }
    if ($number -and -not $translated) { $text = '{0} (0x{1:X8})' -f $text, $number }
    Exit-With $code $text
}

function Close-Com($Object) {
    if ($Object -and [Runtime.InteropServices.Marshal]::IsComObject($Object)) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($Object) }
}

function Assert-Desktop {
    if ([Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0) { Stop-Tool $script:ExitFailed 'RSLogix 500 needs a signed-in desktop session: this script was started from a service (session 0)' }
}

function Get-EmptyFolder([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path -PathType Container)) { Stop-Tool $script:ExitFailed "the output folder does not exist: $Path" }
    $full = (Resolve-Path -LiteralPath $Path).ProviderPath.TrimEnd('\')
    if (@(Get-ChildItem -LiteralPath $full -Force).Count -gt 0) { Stop-Tool $script:ExitFailed "the output folder is not empty: $full" }
    $full
}

# Takes an .RSS file or a folder that holds exactly one.
function New-ScratchCopy([string]$Rss, [string]$Scratch, [string]$Name) {
    if (Test-Path -LiteralPath $Rss -PathType Container) {
        $inside = @(Get-ChildItem -LiteralPath $Rss -Filter '*.rss' -File)
        if ($inside.Count -ne 1) { Stop-Tool $script:ExitFailed "the folder holds $($inside.Count) .RSS files, exactly one is needed: $Rss" }
        $Rss = $inside[0].FullName
    }
    if (-not (Test-Path -LiteralPath $Rss -PathType Leaf) -or [IO.Path]::GetExtension($Rss) -ne '.rss') { Stop-Tool $script:ExitFailed "no such .RSS file: $Rss" }
    $copy = Join-Path $Scratch $Name
    Copy-Item -LiteralPath $Rss -Destination $copy
    $copy
}

# When a person has a project open, RSLogix 500 is left alone: GetActiveProject tells it (page 15).
function Start-RSLogix {
    try { $application = New-Object -ComObject 'RSLogix500.Application' }
    catch { Stop-Tool $script:ExitFailed 'RSLogix 500 is not installed here, or its automation interface is not registered (RSLogix500.Application)' }
    if ($application.GetActiveProject()) { Close-Com $application; Stop-Tool $script:ExitFailed 'refused: a project is open in RSLogix 500 on this computer; close it first' }
    $application.EnableAutoSave = $false
    $application
}

function Open-Rss($Application, [string]$File) {
    $project = $Application.FileOpen($File, $false, $false, $true)
    if (-not $project) { Stop-Tool $script:ExitFailed 'RSLogix 500 did not open the project' }
    $project
}

# Before another file is opened the manual's example (page 26) closes the open project and waits one second.
function Close-Rss($Project) { $Project.Close($true, $false); Start-Sleep -Seconds 1 }

# Upload with the communication settings that are saved in the open project; no question is asked.
function Receive-Program($Application, [int]$Afterwards) {
    $project = $Application.Upload($true, $false, $script:UploadCurrent, $Afterwards)
    if (-not $project) { Stop-Tool $script:ExitFailed 'RSLogix 500 reported no project after the upload' }
    $project
}

function Assert-Name($Project, [string]$Name) {
    if ([string]$Project.Processor.Name -cne $Name) { Stop-Tool $script:ExitFailed "refused: the processor that answers is '$($Project.Processor.Name)', not '$Name'" }
}

function Save-Rss($Project, [string]$File) {
    if (-not $Project.SaveAs($true, $true, $script:NoDbAction, $File) -or -not (Test-Path -LiteralPath $File)) { Stop-Tool $script:ExitFailed "RSLogix 500 did not save $([IO.Path]::GetFileName($File))" }
}

function Write-Lines([string]$File, $Lines) {
    [IO.File]::WriteAllText($File, ((@($Lines) -join "`r`n") + "`r`n"), (New-Object Text.UTF8Encoding($false)))
}

# Program files in use that are neither the header (0), a ladder (1) nor unused (3): page 206. They have no text here.
function Get-OtherFiles($Project) {
    $files = $Project.ProgramFiles
    for ($i = 0; $i -lt $files.Count(); $i++) {
        $file = $files.Item($i)
        if ($file -and $file.InUse -and @(0, 1, 3) -notcontains [int]$file.Type) { [int]$file.FileNumber }
    }
}

# The ladder of every program file, one line for a rung. A rung that RSLogix does not give is an error, never left out silently. Only the
# last one of a file may come without text and is then written so: the manual does not say whether the END rung is counted and has a text.
function Get-Ladder($Project) {
    $all = [ordered]@{}
    $files = $Project.ProgramFiles
    for ($i = 0; $i -lt $files.Count(); $i++) {
        $file = $files.Item($i)
        if (-not $file -or [int]$file.Type -ne 1 -or -not $file.InUse) { continue }      # 1 = ladder
        $lines = @()
        for ($r = 0; $r -lt $file.NumberOfRungs(); $r++) {
            $text = $file.GetRungAsAscii($r)
            if ($null -eq $text -or $text -is [DBNull] -or -not ([string]$text).Trim()) {
                if ($r -eq $file.NumberOfRungs() - 1) { $lines += '{0:0000}  (RSLogix 500 gives no text for the last rung)' -f $r; continue }
                Stop-Tool $script:ExitFailed "RSLogix 500 gives no text for rung $r of file $($file.FileNumber): a protected file or a failure (the manual names no difference)"
            }
            $lines += '{0:0000}  {1}' -f $r, ([string]$text).Trim()
        }
        $all['{0:000}' -f [int]$file.FileNumber] = [pscustomobject]@{ Name = [string]$file.Name; Description = [string]$file.Description; Lines = $lines }
    }
    $all
}

function Export-Text($Project, [string]$Folder) {
    $ladder = Get-Ladder $Project
    New-Item -ItemType Directory -Path (Join-Path $Folder 'ladder') | Out-Null
    foreach ($number in $ladder.Keys) {
        $f = $ladder[$number]
        Write-Lines (Join-Path $Folder "ladder\file$number.txt") (@("file $number $($f.Name)", $f.Description) + $f.Lines)
    }
    $data = @(); $files = $Project.DataFiles
    for ($i = 0; $i -lt $files.Count(); $i++) {
        $d = $files.Item($i)
        if ($d -and -not $d.Reserved) { $data += "$($d.FileNumber)`t$($d.TypeAsString)`t$($d.Name)`t$($d.NumberOfElements)" }
    }
    Write-Lines (Join-Path $Folder 'data-files.txt') $data
    # Page 4: the objects of the symbol database exist in RSLogix 500 "(Professional) versions 5.50 and later".
    try {
        $symbols = @(); $records = $Project.AddrSymRecords
        for ($i = 0; $i -lt $records.Count; $i++) {
            $s = $records.GetRecordViaIndex($i)
            if ($s) { $symbols += (@($s.Address, $s.Symbol, $s.Scope, $s.Description) | ForEach-Object { ([string]$_) -replace '\s+', ' ' }) -join "`t" }
        }
        Write-Lines (Join-Path $Folder 'symbols.txt') ($symbols | Sort-Object)
    }
    catch { Write-Host "symbols.txt is missing: this RSLogix 500 did not give the symbols ($(($_.Exception.Message -replace '\s+', ' ').Trim()))" }
    $cpu = $Project.Processor
    Write-Lines (Join-Path $Folder 'processor.txt') @("name $($cpu.Name)", "type $($cpu.Type)", "program id $($cpu.ProgramID)", "ladder files $($ladder.Count)", "files without text $(@(Get-OtherFiles $Project) -join ' ')".TrimEnd())
    $ladder
}
