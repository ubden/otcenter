# Reads the application of a Modicon M221 over USB with the Transfer Tool of Machine Expert - Basic.
#
# Needs   TransferToolBasic.exe, installed with EcoStruxure Machine Expert - Basic V1.0 or later, and a USB cable to exactly one
#         controller. The tool has no way over the network and does not say which controller answered: the person who plugs the cable
#         answers for it.
# Set up  otcenter-bridge tool add "M221 read" --for read -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\m221-read.ps1" -Tool "C:\Program Files (x86)\Schneider Electric\EcoStruxure Machine Expert-Basic\TransferToolBasic.exe" -Folder "{folder}"
#         -Tool        the full path of TransferToolBasic.exe on your computer; the guide does not name its folder
#         -Words 1000  also saves %MW0 to %MW999 (words.csv), -Bits 512 also %M0 to %M511 (bits.csv); they differ every time
# Leaves  application.smbk
# Exit    0 done, 3 protected (only if the tool says so), 1 every other failure
#
# It only reads: never a download, a restore or a firmware update. Values read in RUN do not belong to one moment (page 14). A script that
# loads is left out: the tool tells neither which controller is on the cable nor whether it is stopped, and the guide demands STOPPED.
#
# Source  Transfer Tool User Guide, EIO0000003441 12/2018, pages 11 to 15,
#         https://cdn.i-pulse.nl/isotron/production/products/2616/EcoStruxure%20Machine%20Expert%20-%20Basic%20-%20Transfer%20Tool_User%20Guide.pdf
#         It asks for "the -c parameter as communication mode" without explaining it; its examples do without, and so does this script.
#
# Not run with the maker's software yet.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$Tool,
    [Parameter(Mandatory = $true)][string]$Folder,
    [ValidateRange(0, 65535)][int]$Words = 0,
    [ValidateRange(0, 65535)][int]$Bits = 0
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false } catch { $null = $_ }      # what otcenter-bridge reads

function Stop-Run([int]$Code, [string]$Text) {
    [Console]::Error.WriteLine(($Text -replace '\s+', ' ').Trim())
    exit $Code
}

if (-not (Test-Path -LiteralPath $Tool -PathType Leaf)) { Stop-Run 1 "-Tool is not a file: $Tool" }
if (-not (Test-Path -LiteralPath $Folder -PathType Container)) { Stop-Run 1 "-Folder does not exist: $Folder" }
$temp = Join-Path ([IO.Path]::GetTempPath()) ('otc-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $temp
$code, $said = 0, ''
try {
    # A name without a folder lies beside the command file (page 13), so no path with a space or a Turkish letter goes through the tool.
    $lines = @('onerror STOP', 'upload application.smbk')
    $names = @('application.smbk')
    if ($Words) { $lines += "backup MW 0 $($Words - 1) words.csv"; $names += 'words.csv' }
    if ($Bits) { $lines += "backup M 0 $($Bits - 1) bits.csv"; $names += 'bits.csv' }
    [IO.File]::WriteAllLines((Join-Path $temp 'read.txt'), $lines)      # UTF-8 without a mark at its beginning
    Push-Location -LiteralPath $temp
    try {
        $ErrorActionPreference = 'Continue'
        $said = (& $Tool '-fread.txt' '-lresult.log' 2>&1 | ForEach-Object { "$_" }) -join ' '
    }
    finally { Pop-Location; $ErrorActionPreference = 'Stop' }
    if ($said -match '\bNOK\b' -or [regex]::Matches($said, '\b(upload|backup) OK\b', 'IgnoreCase').Count -lt $names.Count) {
        $code = if ($said -match 'protected|password') { 3 } else { 1 }
        throw "not everything was read: $said"
    }
    foreach ($name in $names) {
        $file = Get-Item -LiteralPath (Join-Path $temp $name) -ErrorAction SilentlyContinue
        if (-not $file -or $file.Length -eq 0) { throw "the tool reported OK, but $name is missing or empty" }
    }
    foreach ($name in $names) { Copy-Item -LiteralPath (Join-Path $temp $name) -Destination $Folder }
    $said = "application read over USB, $((Get-Item -LiteralPath (Join-Path $temp 'application.smbk')).Length) bytes"
}
catch { if ($code -eq 0) { $code = 1 }; $said = $_.Exception.Message }
finally { Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue }
if ($code -ne 0) { Stop-Run $code $said }
[Console]::Out.WriteLine($said)
exit 0
