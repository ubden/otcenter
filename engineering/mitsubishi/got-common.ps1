# Helpers shared by got-read.ps1 and got-load.ps1. It is no tool of its own.
#
# Needs   Windows PowerShell 5.1; the software, the versions and the source page are named in the two main files.
#
# Not run with the maker's software yet.
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false } catch { $null = $_ }      # what otcenter-bridge reads

# Set by the script that loads: 'before' the transfer a plain failure ends with 6, which promises that nothing was written.
$script:load = ''

function Stop-Run([int]$Code, [string]$Text) {
    if ($script:load -eq 'before' -and $Code -eq 1) { $Code = 6; $Text = "nothing was written: $Text" }
    [Console]::Error.WriteLine(($Text -replace '\s+', ' ').Trim())
    exit $Code
}

# Runs the tool, gives its words back as one text and leaves its exit code in $script:exitCode. If it does not even start, that is no 0.
function Invoke-Tool([string[]]$Arguments) {
    $ErrorActionPreference = 'Continue'
    $global:LASTEXITCODE = -1
    $said = try { (& $Tool @Arguments 2>&1 | ForEach-Object { "$_" }) -join ' ' } catch { $_.Exception.Message -replace '(?s)\s*At [A-Za-z]:\\.*$', '' }
    $script:exitCode = $global:LASTEXITCODE
    $said
}

function Set-Way([string]$To) {
    $setting = @('/commconfig', '/Type', 'Ethernet', '/Ip', $To)
    if ($Port) { $setting += '/Port', "$Port" }
    Invoke-Tool ($setting + @('/Timeout', '30', '/Retry', '0'))
}

# The address is a setting which the tool keeps between two calls, and its help names no exit codes. If a new address were not taken, the
# next call would silently reach the panel of the last time. So the connection is first set to this computer itself, where no panel is:
# the test has to fail there and to succeed at the address of the device. Only then the address is known to be in use.
function Connect-Got {
    if ($Address -notmatch '^\d{1,3}(\.\d{1,3}){3}$' -or $Address -match '^(127|0)\.') { Stop-Run 1 "-Address is no IP address of a panel: $Address" }
    if ($env:OTC_PASSWORD) {
        Stop-Run 5 'a password is set for this device; the Data Transfer Tool takes it only in the open on its command line, so nothing was done'
    }
    $said = Set-Way '127.0.0.1'
    if ($exitCode -ne 0) { Stop-Run 1 "the connection could not be set, nothing was sent: $said" }
    $said = Invoke-Tool @('/commtest')
    if ($exitCode -eq 0) { Stop-Run 1 'refused: the communication test succeeds although no panel can be there, so it proves nothing; nothing was sent' }
    if ($exitCode -eq -1) { Stop-Run 1 "the Data Transfer Tool does not start: $said" }
    $said = Set-Way $Address
    if ($exitCode -ne 0) { Stop-Run 1 "the connection could not be set, nothing was sent: $said" }
    $said = Invoke-Tool @('/commtest')
    if ($exitCode -ne 0) { Stop-Run 4 "no answer from the panel at ${Address}: $said" }
}

# Reads the package data into a file. Gives back the words of the tool; $script:bytes is 0 if nothing complete came.
function Receive-Package([string]$File) {
    $said = Invoke-Tool @('/upload', '/Drv', $Drive, $File)
    $made = Get-Item -LiteralPath $File -ErrorAction SilentlyContinue
    $script:bytes = if ($exitCode -eq 0 -and $made) { $made.Length } else { 0 }
    if (-not $bytes) { Remove-Item -LiteralPath $File -ErrorAction SilentlyContinue }
    $said
}
