# Starts codesys_read.py or codesys_load.py inside CODESYS or a product that is built on it, waits, and hands on its result.
#
# Needs   CODESYS V3.5 SP12 or later with its script engine, ABB Automation Builder 2.x, or the Logic Builder Shell of EcoStruxure Machine
#         Expert; the licence for scripts if it asks for one. The bridge must run as a user who has started the program once.
# Set up  otcenter-bridge tool add "CODESYS source" --for read --minutes 60 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\run-codesys.ps1" -Exe "C:\Program Files\CODESYS 3.5.20.0\CODESYS\Common\CODESYS.exe" -ProfileName "CODESYS V3.5 SP20" -Script codesys_read.py action=source open=yes "project=D:\Projects\{extra}.project" "address={address}" "folder={folder}"
#         The other lines stand in the two scripts.
#         -Exe               CODESYS.exe, "Automation Builder.exe" or LogicBuilderShell.exe
#         -ProfileName       as Help > About shows it; not for LogicBuilderShell.exe
#         -AdditionalFolder  only if several instances of one version are installed
#         -Script            the script beside this file; everything else is name=value and goes to it
#         -TriedOnSpare      only for codesys_load.py, which writes; see there
# Exit    0 done, 3 protected, 4 no answer, 5 sign-in refused, 6 a load was refused or failed before anything was sent, 1 every other failure
#
# User name and password reach the script only as OTC_USER and OTC_PASSWORD. The other values go through a file, because the maker's
# example of --scriptargs loses the backslashes of a path. Without a window CODESYS answers its own questions "with default values":
# codesys_load.py says what it proves before that.
#
# Sources https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_commandline.html (--profile, --additionalfolder,
#         --runscript, --noUI), https://help.plc.abb.com/AB270_en/_cds_commandline.html (Automation Builder),
#         https://product-help.schneider-electric.com/Machine%20Expert/V2.2/en/SoMProg/SoMProg/D-SE-0083835.html (Logic Builder Shell; seen
#         only as a search result)
#
# Not run with the maker's software yet.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [string]$ProfileName = '',
    [string]$AdditionalFolder = '',
    [Parameter(Mandatory = $true)][ValidateSet('codesys_read.py', 'codesys_load.py')][string]$Script,
    [switch]$TriedOnSpare,
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Values = @()
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false } catch { $null = $_ }      # what otcenter-bridge reads

function Stop-Run([int]$Code, [string]$Text) {
    [Console]::Error.WriteLine(($Text -replace '\s+', ' ').Trim())
    exit $Code
}

# Up to the start of the development system a load has not touched anything.
$before = if ($Script -eq 'codesys_load.py') { 6 } else { 1 }
if ($Script -eq 'codesys_load.py' -and -not $TriedOnSpare) {
    Stop-Run 6 'refused: -TriedOnSpare is missing; add it for a try on a spare controller on the bench, and use the line on a machine only after that; nothing was done'
}
if (-not (Test-Path -LiteralPath $Exe -PathType Leaf)) { Stop-Run $before "-Exe is not a file: $Exe" }
$path = Join-Path $PSScriptRoot $Script
if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { Stop-Run $before "the script is missing: $path" }
$isShell = [IO.Path]::GetFileName($Exe) -eq 'LogicBuilderShell.exe'
if (-not $isShell -and -not $ProfileName) { Stop-Run $before 'wrong use: -ProfileName is missing' }
if ("$ProfileName$AdditionalFolder" -match '["\r\n]') { Stop-Run $before 'wrong use: a value holds a quotation mark' }
foreach ($text in $Values) {
    if ($text -notmatch '^[a-z]+=[^\r\n]*$') { Stop-Run $before "wrong use: not name=value: $text" }
}
if ($TriedOnSpare) { $Values += '--tried-on-spare' }

if ($isShell) { $line = '"{0}"' -f $path }
else {
    $line = '--profile="{0}"' -f $ProfileName
    # A backslash before the closing quotation mark would escape it.
    if ($AdditionalFolder) { $line += ' --additionalfolder="{0}"' -f $AdditionalFolder.TrimEnd('\') }
    $line += ' --runscript="{0}" --noUI' -f $path
}

$temp = Join-Path ([IO.Path]::GetTempPath()) ('otc-' + [Guid]::NewGuid().ToString('N'))
$code, $said, $p = 1, '', $null
try {
    $null = New-Item -ItemType Directory -Path $temp
    $answer = Join-Path $temp 'result.txt'
    $env:OTC_RESULT_FILE = $answer
    $env:OTC_VALUES_FILE = Join-Path $temp 'values.txt'
    [IO.File]::WriteAllLines($env:OTC_VALUES_FILE, $Values)
    $env:OTC_HOST = if ($isShell) { 'shell' } else { 'ide' }
    $p = Start-Process -FilePath $Exe -ArgumentList $line -WorkingDirectory $temp -NoNewWindow -PassThru `
        -RedirectStandardOutput (Join-Path $temp 'out.txt') -RedirectStandardError (Join-Path $temp 'err.txt')
    $null = $p.Handle      # without it Windows PowerShell forgets the exit code
    $p.WaitForExit()       # the time limit is that of the bridge
    $lines = @(if (Test-Path -LiteralPath $answer) { Get-Content -LiteralPath $answer -Encoding UTF8 })
    if ($lines.Count -ge 2 -and $lines[0] -match '^\d{1,3}$') { $code, $said = [int]$lines[0], $lines[1] }
    else {
        # Nobody knows how far the script came, so this is never one of the numbers that promise something.
        $last = Get-Content -LiteralPath (Join-Path $temp 'err.txt') | Where-Object { $_.Trim() } | Select-Object -Last 1
        $said = "the development system ended with code $($p.ExitCode) and the script left no result$(if ($TriedOnSpare) { ', look at the controller' }). $last"
    }
}
# As long as the development system has not started, nothing was touched.
catch { $code, $said = $(if ($p) { 1 } else { $before }), $_.Exception.Message }
finally { Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue }
if ($code -ne 0) { Stop-Run $code $said }
[Console]::Out.WriteLine($said)
exit 0
