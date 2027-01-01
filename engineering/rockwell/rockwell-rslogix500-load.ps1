# Loads a stored .RSS into an SLC 500 or MicroLogix processor with RSLogix 500, reads it back and compares the ladder.
# IT CHANGES A MACHINE: the download replaces the program and the data tables (counters, presets, recipes).
#
# It refuses to run without -TriedOnSpare. With this switch you say that you have tried this very line on a spare processor on the
# bench. The try itself needs it too: until then use the line only there.
#
# Needs   the same as rockwell-rslogix500-read.ps1. The processor must already be in Program mode; the script never changes the mode. A
#         person switches it at the machine before the load and starts it afterwards.
# Set up  otcenter-bridge tool add "RSLogix 500 load" --for write --minutes 120 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\rockwell\rockwell-rslogix500-load.ps1" -Project "{folder}" -Confirm "{extra}" -Keep "D:\OTCenter before a load"
#         and, to use it, the same line with -TriedOnSpare at its end, first on the bench.
#         The field of the device for {extra} holds the name of the processor. Which processor answers is decided by the communication
#         settings saved in the stored .RSS, not by the address in OTCenter.
#         -Keep  an existing folder; every run leaves before.rss, after.rss and result.txt there. Without it before.rss is kept only
#                after a failure, in the temporary folder, and the message names it.
# Exit    0 loaded and compared equal, 3 protected, 4 no answer (both only before the download), 6 refused or failed before the download, 1 failed after it began
#
# Refused before anything is sent: another name or type than the stored project; a processor that does not report Program, is faulted or
# holds online edits; forces in the processor or in the stored project, or no clear answer about them; program files that are no ladder
# and could not be compared; a processor whose program could not be read first.
# Data tables are loaded but not compared. If the time limit of the bridge ends the script, RSLogix 500 stays open: close it by hand.
#
# Source  the manual named in rockwell-rslogix500-read.ps1; Download on page 29 (Program mode, key at REM or PROG, RSLogix offline, returns
#         True or False), the states of a processor on page 205. Page 48 prints other numbers, those of RSLogix 5: 2 and 10 mean Program
#         in the table for RSLogix 500 and a running processor in neither of them. Forces: bit S:1/6 of the status file, "forces
#         installed" in the instruction set manuals 1747-RM001 (appendix B) and 1766-RM001, read with GetDataValue (page 77).
#
# Not run with the maker's software yet.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Project,
    [Parameter(Mandatory = $true)][string]$Confirm,
    [string]$Keep = '',
    [switch]$TriedOnSpare
)
. (Join-Path $PSScriptRoot 'rockwell-rslogix500-common.ps1')
$Writes = $true
if (-not $TriedOnSpare) { Exit-With $ExitFailed 'refused: -TriedOnSpare is missing; add it for a try on a spare processor on the bench, and use the line on a machine only after that; nothing was done' }

# Forces go along with a project and move an output whatever the program says. Only a clear 0 counts.
function Assert-NoForces($Holder, [string]$Before) {
    $bit = ([string]$Holder.DataFiles.GetDataValue('S:1/6')).Trim()
    if ($bit -ne '0') { Stop-Tool $ExitFailed "$Before has forces, or RSLogix 500 does not tell it (S:1/6 is '$bit'); a person has to look at them" }
}

$rslogix = $null
$scratch = Join-Path ([IO.Path]::GetTempPath()) ('otcrs' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$failure = $null
try {
    Assert-Desktop
    New-Item -ItemType Directory -Path $scratch | Out-Null
    $target = $scratch
    if ($Keep) {
        if (-not (Test-Path -LiteralPath $Keep -PathType Container)) { Stop-Tool $ExitFailed "the folder for -Keep does not exist: $Keep" }
        $target = (New-Item -ItemType Directory -Path (Join-Path (Resolve-Path -LiteralPath $Keep).ProviderPath (Get-Date -Format 'yyyyMMdd-HHmmss'))).FullName
    }
    $copy = New-ScratchCopy $Project $scratch 'copy.rss'
    $again = New-ScratchCopy $Project $scratch 'load.rss'
    $rslogix = Start-RSLogix

    $stored = Open-Rss $rslogix $copy
    $type = [string]$stored.Processor.Type
    $way = "$($stored.Processor.DriverName) $($stored.Processor.Node)"
    $want = Get-Ladder $stored
    if ($want.Count -eq 0) { Stop-Tool $ExitFailed 'refused: the stored project has no ladder file' }
    Assert-NoForces $stored 'refused: the stored project'
    $other = @(Get-OtherFiles $stored)
    if ($other.Count) { Stop-Tool $ExitFailed "refused: program file $($other[0]) of the stored project is no ladder and could not be compared" }

    $present = Receive-Program $rslogix $GoOnlineAfter      # online: only then the mode can be read
    Assert-Name $present $Confirm
    $cpu = $present.Processor
    if ([string]$cpu.Type -ne $type) { Stop-Tool $ExitFailed "refused: the type of the processor is $($cpu.Type), the project is for $type" }
    if (-not $present.Online) { Stop-Tool $ExitFailed 'refused: RSLogix 500 is not online, so the mode of the processor is not known' }
    if ($cpu.Faulted) { Stop-Tool $ExitFailed 'refused: the processor is faulted; a person has to look at it first' }
    if ($cpu.EditsPresent) { Stop-Tool $ExitFailed 'refused: the processor holds online edits that were not finished' }
    Assert-NoForces $present 'refused: the processor'
    if (@(2, 10) -notcontains [int]$cpu.ProcessorMode) { Stop-Tool $ExitFailed "refused: the processor is not in Program (state $([int]$cpu.ProcessorMode)); a person switches it at the machine" }
    $present = $rslogix.GoOffline($true, $false)
    if (-not $present) { Stop-Tool $ExitFailed 'RSLogix 500 did not go offline again' }
    Save-Rss $present (Join-Path $target 'before.rss')

    Close-Rss $present
    $load = Open-Rss $rslogix $again
    if ("$($load.Processor.DriverName) $($load.Processor.Node)" -cne $way) { Stop-Tool $ExitFailed 'refused: the communication settings of the project changed meanwhile' }
    $Done = 'the download was asked for: look at the processor before anybody starts it'
    if (-not $load.Download($true, $GoOfflineAfter, 0)) { Stop-Tool $ExitFailed 'RSLogix 500 reported that the download failed' }

    $after = Receive-Program $rslogix $GoOfflineAfter
    Save-Rss $after (Join-Path $target 'after.rss')
    Assert-Name $after $Confirm
    $have = Get-Ladder $after
    $wrong = @(@($want.Keys) + @($have.Keys) | Sort-Object -Unique | Where-Object {
            -not $want.Contains($_) -or -not $have.Contains($_) -or (@($want[$_].Lines) -join "`n") -cne (@($have[$_].Lines) -join "`n") })
    Write-Lines (Join-Path $target 'result.txt') (@("processor $Confirm, type $type", "ladder files compared $($want.Count), different $($wrong.Count)") + @($wrong | ForEach-Object { "different: file $_" }))
    if ($wrong.Count -gt 0) { Stop-Tool $ExitFailed "loaded, but $($wrong.Count) ladder files differ from the project (first: $($wrong[0]))" }
    Assert-NoForces $after 'loaded and equal, but the processor now'
    [Console]::Out.WriteLine("loaded, $($want.Count) ladder files read back and equal; the data tables were not compared; a person starts the processor")
}
catch { $failure = $_ }
if ($rslogix) { try { $rslogix.Quit($true, $false) } catch { } ; Close-Com $rslogix }
if ($failure -and $Done -and -not $Keep) {      # the only copy of what the processor held
    $saved = Join-Path $scratch 'before.rss'
    $kept = Join-Path ([IO.Path]::GetTempPath()) ('otc-before-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.rss')
    try { Move-Item -LiteralPath $saved -Destination $kept; $Done += "; program before: $kept" }
    catch { $Done += "; program before: $saved"; $scratch = '' }
}
if ($scratch -and (Test-Path -LiteralPath $scratch)) { Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction SilentlyContinue }
if ($failure) { Complete-Failure $failure }
exit 0
