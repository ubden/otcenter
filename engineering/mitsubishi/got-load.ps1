# Loads package data (the project) into a GOT2000 or GOT SIMPLE panel over Ethernet, reads it back and compares it byte for byte.
# IT CHANGES A PANEL: the screen of the machine is away during the transfer and the restart that follows, and data in the panel that the
# package does not use may be deleted.
#
# It refuses to run without -TriedOnSpare. With this switch you say that you have tried this very line on a spare panel on the bench. The
# try itself needs it too: until then use the line only there.
#
# Needs   the same as got-read.ps1, and somebody at the machine who can do without the panel.
# Set up  otcenter-bridge tool add "GOT load" --for write --minutes 120 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\mitsubishi\got-load.ps1" -Tool "C:\Program Files\MELSOFT\DataTransfer\DtComm2000.exe" -Address "{address}" -Folder "{folder}"
#         and, to use it, the same line with -TriedOnSpare at its end, first on the bench. -Tool, -Port and -Drive as in got-read.ps1.
#         -Pause 30  seconds before each of ten attempts to read the package back after the restart
# Exit    0 loaded, read back and equal; 4 no answer and 5 a password is needed, 6 refused or failed (all three only before the transfer); 1 failed after it began.
#         Whether a panel gives a package back byte for byte is not documented. If yours does not, this script ends with 1 on the bench
#         already and is of no use for it.
#
# Refused before anything is sent: a panel whose package could not be read first, a panel or project with a password. The help says that
# a package for another type of panel is refused by the tool. The option /InitSRAM, which clears the memory of the user, is not used.
# The tool tells no name of a panel: only the address says which one it is. Check it in OTCenter before every load.
#
# Source  Data Transfer Tool Function Help, BCN-P5670-AR (04/2023), pages 32, 43 to 48 and 74,
#         https://dl.mitsubishielectric.com/dl/fa/document/manual/got/bcn-p5670/bcnp5670ar.pdf
#
# Not run with the maker's software yet.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$Tool,
    [Parameter(Mandatory = $true)][string]$Address,
    [Parameter(Mandatory = $true)][string]$Folder,
    [ValidateRange(0, 65534)][int]$Port = 0,
    [ValidateSet('A', 'B', 'C', 'E', 'F', 'G')][string]$Drive = 'C',
    [ValidateRange(1, 600)][int]$Pause = 30,
    [switch]$TriedOnSpare
)
. (Join-Path $PSScriptRoot 'got-common.ps1')
$load = 'before'
if (-not $TriedOnSpare) { Stop-Run 1 'refused: -TriedOnSpare is missing; add it for a try on a spare panel on the bench, and use the line on a machine only after that; nothing was done' }

if (-not (Test-Path -LiteralPath $Tool -PathType Leaf)) { Stop-Run 1 "-Tool is not a file: $Tool" }
if (-not (Test-Path -LiteralPath $Folder -PathType Container)) { Stop-Run 1 "-Folder does not exist: $Folder" }
$packages = @(Get-ChildItem -LiteralPath $Folder -Recurse -File | Where-Object { $_.Extension -eq '.GTXS' })
if ($packages.Count -ne 1 -or $packages[0].Length -eq 0) { Stop-Run 1 "the folder must hold exactly one .GTXS file, it holds $($packages.Count)" }
Connect-Got

$back = Join-Path ([IO.Path]::GetTempPath()) ('otc-' + [Guid]::NewGuid().ToString('N') + '.GTXS')
$sent = $false
try {
    # What the panel holds now: it shows that the connection, the drive and the access are right.
    $said = Receive-Package $back
    if (-not $bytes) { Stop-Run $(if ($said -match 'password') { 5 } else { 1 }) "the present package could not be read, so nothing was sent: $said" }
    Remove-Item -LiteralPath $back

    # The address is a setting for everybody on this computer. Somebody may have used the tool since the first test.
    $said = Set-Way $Address
    if ($exitCode -ne 0) { Stop-Run 1 "the connection could not be set again, nothing was sent: $said" }

    # Always 1 from here on: only that tells the bridge that the panel may have been changed.
    $sent = $true
    $load = 'begun'
    $said = Invoke-Tool @('/download', '/Drv', $Drive, $packages[0].FullName)
    if ($exitCode -ne 0) { Stop-Run 1 "the transfer was started and failed, the panel may hold a part of the project: $said" }
    foreach ($round in 1..10) {
        Start-Sleep -Seconds $Pause
        $said = Receive-Package $back
        if ($bytes) { break }
    }
    if (-not $bytes) { Stop-Run 1 "the project was sent, but it could not be read back: $said" }
    if ((Get-FileHash -LiteralPath $back).Hash -ne (Get-FileHash -LiteralPath $packages[0].FullName).Hash) {
        Stop-Run 1 "the project was sent, but the panel gives back something else ($bytes bytes instead of $($packages[0].Length)); look at the panel"
    }
}
catch { Stop-Run 1 "$($_.Exception.Message); $(if ($sent) { 'the transfer was started, look at the panel' } else { 'nothing was sent' })" }
finally { Remove-Item -LiteralPath $back -ErrorAction SilentlyContinue }
[Console]::Out.WriteLine("loaded, read back and equal, $bytes bytes; the panel was restarted")
exit 0
