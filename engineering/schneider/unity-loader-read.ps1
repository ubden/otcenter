# Reads the application of a Modicon M340, M580 or Momentum over the network with the command line of Unity Loader.
#
# Needs   Unity Loader with UlUmas.exe in its folder. The manual is of 2015; that it works with the firmware of today's M580 is not stated
#         there. Premium and Quantum have no way over an IP address in it.
# Set up  otcenter-bridge tool add "Unity Loader read" --for read --minutes 60 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\unity-loader-read.ps1" -Tool "C:\Program Files (x86)\Schneider Electric\Unity Loader\UlUmas.exe" -Address "{address}" -Folder "{folder}"
#         -Tool  the full path of UlUmas.exe on your computer; the folder above is only an example
#         -Data  also saves the values of the variables (values.dat); they differ every time
# Leaves  application.sta if the project was built with its upload information, else application.stm: a backup that Control Expert cannot
#         open, but Unity Loader can load again
# Exit    0 done, 1 every failure. The manual names no exit codes and no texts of errors, so a silent controller or a password cannot be
#         told from another failure; the file decides, and a word like "error" in the answer counts as a failure.
#
# It only reads: never Run, Stop, a download or a Windows command. Not for safety controllers: the script cannot tell them. A script that
# loads is left out: the manual demands that a person compares the MAC address first, warns that the program carries out commands
# "without additional checks" and stops the controller, and describes no answer by which a script could tell state, model or success.
#
# Source  Unity Loader manual 33003805 06/2015, pages 51 to 55 (Open, U1App, U1Dat, Close, Bye, ?),
#         https://media.distributordatasolutions.com/schneider/2016q2/882ecef5c053edcbe4b439a6511b7087be7cc0ed.pdf
#         Its table spells the command U1App, its example UlApp; the script asks the program with ? and takes the spelling from there.
#
# Not run with the maker's software yet.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$Tool,
    [Parameter(Mandatory = $true)][string]$Address,
    [Parameter(Mandatory = $true)][string]$Folder,
    [switch]$Data
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false } catch { $null = $_ }      # what otcenter-bridge reads

function Stop-Run([int]$Code, [string]$Text) {
    [Console]::Error.WriteLine(($Text -replace '\s+', ' ').Trim())
    exit $Code
}

# Runs lines of commands and gives back what the program said. All names in them are short and relative: how the program reads quotation
# marks or letters outside ASCII is not documented.
function Invoke-Loader([string[]]$Lines) {
    [IO.File]::WriteAllLines((Join-Path $temp 'commands.txt'), $Lines, [Text.Encoding]::ASCII)
    $log = Join-Path $temp 'loader.log'
    Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
    Push-Location -LiteralPath $temp
    try {
        $ErrorActionPreference = 'Continue'
        $said = (& $Tool '-s:commands.txt' '-l:loader.log' 2>&1 | ForEach-Object { "$_" }) -join ' '
    }
    finally { Pop-Location }
    if (Test-Path -LiteralPath $log) { $said += ' ' + ((Get-Content -LiteralPath $log) -join ' ') }
    $said
}

# A word that tells of a failure, but not "no error" or "0 errors".
function Test-Trouble([string]$Text) { ($Text -replace '(?i)\b(no|0|without) errors?\b', '') -match '\b(errors?|failed|failure|refused|aborted|denied|timeout)\b' }

if (-not (Test-Path -LiteralPath $Tool -PathType Leaf)) { Stop-Run 1 "-Tool is not a file: $Tool" }
if (-not (Test-Path -LiteralPath $Folder -PathType Container)) { Stop-Run 1 "-Folder does not exist: $Folder" }
if ($Address -notmatch '^[A-Za-z0-9.\-]+$') { Stop-Run 1 "-Address is no IP address or host name: $Address" }
$temp = Join-Path ([IO.Path]::GetTempPath()) ('otc-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $temp
$code, $said = 0, ''
try {
    $list = Invoke-Loader @('?', 'Bye')
    $upload = if ($list -cmatch '\bU1App\b') { 'U1App' } elseif ($list -cmatch '\bUlApp\b') { 'UlApp' }
    else { throw "the program lists no command for reading an application: $list" }
    # An application without upload information gives no .sta. That the program refuses it then is assumed.
    $done = $null
    foreach ($name in 'application.sta', 'application.stm') {
        $said = Invoke-Loader @("Open $Address", "$upload $name", 'Close', 'Bye')
        $file = Get-Item -LiteralPath (Join-Path $temp $name) -ErrorAction SilentlyContinue
        if ($file -and $file.Length -gt 0 -and -not (Test-Trouble $said)) { $done = $file; break }
    }
    if (-not $done) { throw "no complete application was read from ${Address}: $said" }
    if ($Data) {
        $said = Invoke-Loader @("Open $Address", "$($upload -replace 'App', 'Dat') values.dat", 'Close', 'Bye')
        $values = Get-Item -LiteralPath (Join-Path $temp 'values.dat') -ErrorAction SilentlyContinue
        if (-not $values -or $values.Length -eq 0 -or (Test-Trouble $said)) { throw "the values were not read: $said" }
        Copy-Item -LiteralPath $values.FullName -Destination $Folder
    }
    Copy-Item -LiteralPath $done.FullName -Destination $Folder
    $said = "$($done.Name) read, $($done.Length) bytes"
}
catch { $code, $said = 1, $_.Exception.Message }
finally { Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue }
if ($code -ne 0) { Stop-Run $code $said }
[Console]::Out.WriteLine($said)
exit 0
