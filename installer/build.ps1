# Builds the interface and the programs, collects them in out\files and makes the portable ZIP
# and the setup.
#
#   installer\build.ps1                     everything new, one after the other
#   installer\build.ps1 -Key <file>         a release: also writes and signs the manifest, without
#                                           which nobody is offered this version as an update
#   installer\build.ps1 -Ready <folder>     a trial with programs that are ready in a folder
#   installer\build.ps1 -Sign <command>     signs programs and setup. $f stands for the file and
#                                           $q for a quotation mark, as in Inno Setup
#
# The key is made by release-key.mjs. Its passphrase is asked for at the beginning, or comes from
# the environment variable OTCENTER_KEY_PASSPHRASE.
#
# Ends with 0 when the setup was made and with 3 when only Inno Setup is missing.
param([string]$Ready, [string]$Sign, [string]$Key)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3
$root = Split-Path $PSScriptRoot
$out = Join-Path $PSScriptRoot 'out'
$files = Join-Path $out 'files'
$env:CARGO_BUILD_JOBS = '2'
# Taken away at once: no program but the one that signs has to know it.
$passphrase = $env:OTCENTER_KEY_PASSPHRASE
$env:OTCENTER_KEY_PASSPHRASE = $null

function Say($turkish, $english) {
    Write-Host $turkish
    Write-Host "  $english" -ForegroundColor DarkGray
}

# A trial goes on with what a release must not have.
function Wrong($turkish, $english) {
    if (-not $Ready) { throw "$turkish`n$english" }
    Write-Warning "$turkish`n$english"
}

function Run($folder, $program, [string[]]$arguments) {
    Push-Location $folder
    try { & $program @arguments } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw "$program $arguments`: $LASTEXITCODE" }
}

# release-key.mjs with the key and its passphrase.
function Use-Key($what, $about) {
    $env:OTCENTER_KEY_PASSPHRASE = $passphrase
    try {
        Run $root 'node' @('installer\release-key.mjs', $what, $Key, $about)
    } finally {
        $env:OTCENTER_KEY_PASSPHRASE = $null
    }
}

function Write-Sums($folder, $names) {
    $lines = foreach ($name in $names) {
        $sum = (Get-FileHash -Algorithm SHA256 (Join-Path $folder $name)).Hash.ToLower()
        "$sum  $name"
    }
    [IO.File]::WriteAllText((Join-Path $folder 'SHA256SUMS.txt'), ($lines -join "`n") + "`n")
}

function Find-Compiler {
    # Unpacked here with /PORTABLE=1, which leaves nothing in Windows.
    $own = Join-Path $root 'tools\inno-setup\ISCC.exe'
    if (Test-Path $own) { return $own }
    $found = Get-Command ISCC.exe -ErrorAction Ignore
    if ($found) { return $found.Source }
    $keys = 'HKLM:\SOFTWARE', 'HKLM:\SOFTWARE\WOW6432Node', 'HKCU:\SOFTWARE' |
        ForEach-Object { "$_\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 7*_is1" }
    foreach ($key in Get-ItemProperty $keys -ErrorAction Ignore) {
        $path = Join-Path $key.InstallLocation 'ISCC.exe'
        if (Test-Path $path) { return $path }
    }
}

# Package and program
$programs = [ordered]@{
    'otc-server'  = 'otcenter.exe'
    'otc-card'    = 'otcenter-card.exe'
    'otc-desktop' = 'otcenter-desktop.exe'
    'otc-bridge'  = 'otcenter-bridge.exe'
}

Push-Location $root
try { $about = cargo metadata --no-deps --offline --format-version 1 | ConvertFrom-Json } finally { Pop-Location }
$version = ($about.packages | Where-Object name -eq 'otc-server').version
if ($version -notmatch '^\d+\.\d+\.\d+$') {
    throw "Sürüm yalnızca üç sayıdan oluşmalı: $version`nThe version has to be three numbers: $version"
}

# Before the long part: everything that a release needs.
if ($Key) {
    if ($Ready) {
        throw "Hazır programlarla yapılan bir deneme imzalanmaz.`nA trial with ready programs is not signed."
    }
    if (-not (Find-Compiler)) {
        throw "İmzalanacak kurulum dosyası için Inno Setup 7 gerekli.`nInno Setup 7 is needed for the setup that is signed."
    }
    $Key = (Resolve-Path $Key).Path
    if (-not $passphrase) {
        $typed = Read-Host -AsSecureString 'Anahtarın parolası / Passphrase of the key'
        $passphrase = (New-Object Management.Automation.PSCredential 'key', $typed).GetNetworkCredential().Password
    }
    Use-Key 'check' $version
}

if ($Ready) {
    $from = (Resolve-Path $Ready).Path
} else {
    # The page about the program shows this day.
    $env:OTCENTER_BUILT = [DateTime]::Now.ToString('yyyy-MM-dd', [Globalization.CultureInfo]::InvariantCulture)
    Say 'Arayüz derleniyor' 'Building the interface'
    Run (Join-Path $root 'web') 'pnpm' @('build')
    # Without the first one the programs need the Visual C++ Runtime, which many computers lack.
    # With the second one Windows takes its libraries only from System32.
    $env:RUSTFLAGS = '-C target-feature=+crt-static -C link-arg=/DEPENDENTLOADFLAG:0x800'
    foreach ($package in $programs.Keys) {
        Say "$package derleniyor" "Building $package"
        Run $root 'cargo' @('build', '--release', '--locked', '-p', $package)
    }
    Remove-Item Env:RUSTFLAGS, Env:OTCENTER_BUILT
    $from = Join-Path $about.target_directory 'release'
}

if (Test-Path $files) { Remove-Item $files -Recurse -Force }
$null = New-Item -ItemType Directory -Force $files
foreach ($program in $programs.Values) {
    Copy-Item (Join-Path $from $program) $files
}
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $files 'LICENSE.txt')
Copy-Item (Join-Path $root 'docs\kurulum.md') $files
# Others allow their work inside the programs when their licences go with it.
Run $root 'node' @('installer\licences.mjs', (Join-Path $files 'THIRD-PARTY-LICENSES.txt'))
Copy-Item (Join-Path (rustc --print sysroot) 'share\doc\rust\COPYRIGHT-library.html') `
    (Join-Path $files 'RUST-LIBRARY-LICENSES.html')

# The setup relies on these commands and on equal versions.
foreach ($program in 'otcenter.exe', 'otcenter-card.exe', 'otcenter-bridge.exe') {
    $says = & (Join-Path $files $program) --version
    if ("$says" -notmatch " $([regex]::Escape($version))$") {
        Wrong "$program başka bir sürümden: $says" "$program is of another version: $says"
    }
}
$shown = (Get-Item (Join-Path $files 'otcenter-desktop.exe')).VersionInfo.FileVersion
if ($shown -ne $version) {
    Wrong "otcenter-desktop.exe başka bir sürümden: $shown" "otcenter-desktop.exe is of another version: $shown"
}
foreach ($program in 'otcenter.exe', 'otcenter-card.exe') {
    # Through cmd: this PowerShell takes every line on stderr for an error.
    cmd /c "`"$(Join-Path $files $program)`" service install --help >nul 2>nul"
    if ($LASTEXITCODE -ne 0) {
        Wrong "$program `"service install`" komutunu bilmiyor" "$program does not know `"service install`""
    }
}
cmd /c "`"$(Join-Path $files 'otcenter.exe')`" service install --help 2>nul | findstr /L /C:--earlier >nul"
if ($LASTEXITCODE -ne 0) {
    Wrong 'otcenter.exe "--earlier" seçeneğini bilmiyor; kurulum önceki sürüme dönemez' `
        'otcenter.exe does not know "--earlier", so the setup cannot go back to the earlier version'
}

foreach ($program in $programs.Values) {
    $bytes = [IO.File]::ReadAllBytes((Join-Path $files $program))
    if ([Text.Encoding]::ASCII.GetString($bytes) -match 'VCRUNTIME140') {
        Wrong "$program Visual C++ Runtime olmadan açılmaz" "$program does not start without the Visual C++ Runtime"
    }
}

# Programs of others. Nothing in OTCenter uses them yet.
foreach ($tool in 'restic', 'rclone') {
    $parts = "$tool.exe", "$tool-LICENSE.txt" | ForEach-Object { Join-Path $PSScriptRoot "tools\$_" }
    $missing = @($parts | Where-Object { -not (Test-Path $_) })
    if ($missing) {
        Say "$tool alınmadı, eksik: $missing" "$tool was left out, missing: $missing"
    } else {
        Copy-Item $parts $files
    }
}

if ($Sign) {
    foreach ($program in $programs.Values) {
        $path = Join-Path $files $program
        cmd /c $Sign.Replace('$f', "`"$path`"").Replace('$q', '"')
        if ($LASTEXITCODE -ne 0) { throw "$program imzalanamadı`nCannot sign $program" }
    }
}
Write-Sums $files (Get-ChildItem $files -File | Sort-Object Name).Name

$name = "OTCenter-$version"
if ($Ready) { $name += '-trial' }
# They would belong to another setup.
Remove-Item (Join-Path $out "$name.json"), (Join-Path $out "$name.json.sig") -ErrorAction Ignore
$products = @("$name-portable.zip")
Compress-Archive -Force (Join-Path $out $products[0]) -Path "$files\*", (Join-Path $PSScriptRoot 'portable\*')
Say "Kurulumsuz sürüm: $($products[0])" 'Without installation'

$compiler = Find-Compiler
if ($compiler) {
    $arguments = @("/DAppVersion=$version", "/O$out", "/F$name-setup")
    if ($Sign) { $arguments += '/DSign', "/Sotcenter=$Sign" }
    Run $PSScriptRoot $compiler ($arguments + 'otcenter.iss')
    $products += "$name-setup.exe"
    Say "Kurulum dosyası: $name-setup.exe" 'Setup'
    if ($Key) {
        Use-Key 'sign' (Join-Path $out "$name-setup.exe")
        $products += "$name.json", "$name.json.sig"
    }
}
Write-Sums $out $products
if ($Key) {
    Say 'Sürüm imzalandı. Yayımlama adımları: docs\guncelleme.md' 'The release is signed. The next steps are in docs\guncelleme.md'
} else {
    Say 'İmzalı bildirim yok (-Key verilmedi): bu dosyalar elle kurulabilir, ama kurulu programlara güncelleme olarak sunulmaz.' `
        'There is no signed manifest (no -Key): these files can be installed by hand, but installed programs are not offered them as an update.'
}
if (-not $compiler) {
    Say 'Kurulum dosyası yapılmadı: Inno Setup 7 bu bilgisayarda yok. https://jrsoftware.org/isdl.php adresinden kurup yeniden çalıştırın.' `
        'No setup was made: Inno Setup 7 is not on this computer. Install it from https://jrsoftware.org/isdl.php and run this again.'
    exit 3
}
