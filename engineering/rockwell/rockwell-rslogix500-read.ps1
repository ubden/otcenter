# Reads the program out of an SLC 500 or MicroLogix processor with RSLogix 500, or turns a stored .RSS into text.
#
# Needs   RSLogix 500 5.50 or later with its activation and its automation interface, RSLinx Classic with the driver, a signed-in and
#         unlocked desktop session, and nobody who works with RSLogix 500 on this computer meanwhile. "upload" needs an .RSS file of
#         this processor in which the communication settings (driver, node) were saved: they decide which processor answers, not the
#         address in OTCenter. Therefore the name of the processor is compared with -Confirm.
# Set up  otcenter-bridge tool add "RSLogix 500 read" --for read -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\rockwell\rockwell-rslogix500-read.ps1" -Action upload -Project "D:\RSS\{extra}.RSS" -Confirm "{extra}" -Out "{folder}"
#         otcenter-bridge tool add "RSLogix 500 export" --for export -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\rockwell\rockwell-rslogix500-read.ps1" -Action export -Project "{project}" -Out "{folder}"
#         The field of the device for {extra} holds the name of the processor; its .RSS file carries the same name.
# Leaves  program.rss ("upload" only, complete), ladder\fileNNN.txt, data-files.txt, symbols.txt (if RSLogix gives them), processor.txt
# Exit    0 done, 3 protected, 4 no answer from the processor, 1 every other failure
#
# It only reads and ends offline: no change of the mode, no download. The given .RSS file is copied first and never opened itself.
# If the time limit of the bridge ends the script, RSLogix 500 stays open: close it by hand.
#
# Source  "RSLogix Automation Interface Reference Manual", LOGIX-RM001B-EN-P, June 2002,
#         https://literature.rockwellautomation.com/idc/groups/literature/documents/rm/logix-rm001_-en-p.pdf (refused the download, read
#         from a copy): pages 14-18 (FileOpen, Upload, Quit), 32 (SaveAs), 45-49 (Processor), 95-100 (LadderFile), 205-213 (numbers).
#
# Not run with the maker's software yet.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][ValidateSet('upload', 'export')][string]$Action,
    [Parameter(Mandatory = $true)][string]$Project,
    [Parameter(Mandatory = $true)][string]$Out,
    [string]$Confirm = ''
)
. (Join-Path $PSScriptRoot 'rockwell-rslogix500-common.ps1')

$rslogix = $null
$scratch = Join-Path ([IO.Path]::GetTempPath()) ('otcrs' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$failure = $null
try {
    if ($Action -eq 'upload' -and -not $Confirm) { Stop-Tool $ExitFailed 'wrong use: -Confirm with the name of the processor is missing' }
    Assert-Desktop
    $target = Get-EmptyFolder $Out
    New-Item -ItemType Directory -Path $scratch | Out-Null
    $copy = New-ScratchCopy $Project $scratch 'copy.rss'
    $rslogix = Start-RSLogix
    $open = Open-Rss $rslogix $copy
    if ($Action -eq 'upload') {
        $open = Receive-Program $rslogix $GoOfflineAfter
        Assert-Name $open $Confirm
        Save-Rss $open (Join-Path $target 'program.rss')
    }
    $ladder = Export-Text $open $target
    if ($ladder.Count -eq 0) { Stop-Tool $ExitFailed 'the program has no ladder file: nothing was read' }
    $other = @(Get-OtherFiles $open)
    $rest = if ($other.Count) { "; program files without text here: $($other -join ', ')" } else { '' }
    [Console]::Out.WriteLine("ladder files $($ladder.Count), rungs $(($ladder.Values | ForEach-Object { $_.Lines.Count } | Measure-Object -Sum).Sum)$rest")
}
catch { $failure = $_ }
if ($rslogix) { try { $rslogix.Quit($true, $false) } catch { } ; Close-Com $rslogix }
if (Test-Path -LiteralPath $scratch) { Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction SilentlyContinue }
if ($failure) { Complete-Failure $failure }
exit 0
