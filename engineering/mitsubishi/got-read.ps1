# Reads the package data (the project) of a GOT2000 or GOT SIMPLE panel over Ethernet with the Data Transfer Tool.
#
# Needs   DtComm2000.exe of the Data Transfer Tool (GT Works3) and an account with administrator rights that needs no question of Windows.
#         The help excludes virtual machines and remote desktop. GT Designer3 must not talk to the panel meanwhile.
# Set up  otcenter-bridge tool add "GOT read" --for read -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\mitsubishi\got-read.ps1" -Tool "C:\Program Files\MELSOFT\DataTransfer\DtComm2000.exe" -Address "{address}" -Folder "{folder}"
#         -Tool         the full path of DtComm2000.exe on your computer
#         -Port         the port of the panel (1024 to 65534); without it the tool uses its own setting
#         -Drive C      the drive with the package data, C without it
#         -Resources A  also reads the resource data (recipes, logs, alarms) of this drive; they differ every time
# Leaves  project.GTXS, resources\*
# Exit    0 done, 4 no answer from the panel, 5 the panel has a password, 1 every other failure. The help names no exit codes for the tool:
#         the file decides, and any code other than 0 counts as a failure.
#
# It only reads. A panel with a data transfer password is not read, because the tool takes the password only on its command line, where
# everybody on the computer can see it. The tool keeps the address: who starts it later by hand finds it there.
#
# Source  Data Transfer Tool Function Help, BCN-P5670-AR (04/2023), pages 13 and 43 to 50 (/commconfig, /commtest, /upload, /resourceup),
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
    [ValidateSet('', 'A', 'B', 'D', 'E', 'F', 'G')][string]$Resources = ''
)
. (Join-Path $PSScriptRoot 'got-common.ps1')

if (-not (Test-Path -LiteralPath $Tool -PathType Leaf)) { Stop-Run 1 "-Tool is not a file: $Tool" }
if (-not (Test-Path -LiteralPath $Folder -PathType Container)) { Stop-Run 1 "-Folder does not exist: $Folder" }
$Folder = (Resolve-Path -LiteralPath $Folder).ProviderPath
Connect-Got
$said = Receive-Package (Join-Path $Folder 'project.GTXS')
# The words of the tool are not documented; "password" is a guess, and nothing was written.
if (-not $bytes) { Stop-Run $(if ($said -match 'password') { 5 } else { 1 }) "no package data was read from drive ${Drive}: $said" }
if ($Resources) {
    $to = Join-Path $Folder 'resources'
    $null = New-Item -ItemType Directory -Path $to -Force
    $said = Invoke-Tool @('/resourceup', '/Drv', $Resources, '/Dest', $to, 'all')
    if ($exitCode -ne 0 -or -not (Get-ChildItem -LiteralPath $to -Recurse -File)) { Stop-Run 1 "the resource data of drive $Resources was not read: $said" }
}
[Console]::Out.WriteLine("package data read, $bytes bytes")
exit 0
