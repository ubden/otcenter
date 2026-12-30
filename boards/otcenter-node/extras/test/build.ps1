# Builds and runs the tests on Windows with cl.exe. Needs no network and no Arduino core: first the
# portable part, then the part of each chip against the stand-ins in fake. The stand-ins prove
# that the code fits to the declarations as they were read, not that it runs on a chip.
#
#   powershell -File build.ps1 -Out <folder outside the repository> [-Asan] [-HostBoard] [-Seed <n>]
#
# -Asan: a 32-bit build with the address sanitizer. -HostBoard: also host_board.exe, a board
# that runs on this computer. -Seed: other random input. Set VCVARS when vcvarsall.bat lies elsewhere.
param([Parameter(Mandatory)][string]$Out, [switch]$Asan, [switch]$HostBoard, [uint64]$Seed = 0)
$ErrorActionPreference = 'Stop'
$env:OTC_SEED = $Seed

$source = (Resolve-Path "$PSScriptRoot\..\..\src").Path
$vcvars = $env:VCVARS
if (-not $vcvars) {
    $vcvars = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"
}
$arch = if ($Asan) { 'x86' } else { 'x64' }
cmd /c "`"$vcvars`" $arch >nul && set" | ForEach-Object {
    if ($_ -match '^([^=]+)=(.*)$') { Set-Item "env:$($Matches[1])" $Matches[2] }
}

$dir = Join-Path $Out $(if ($Asan) { 'asan' } else { 'release' })
foreach ($part in 'lib', 'test', 'host', 'esp32\other', 'esp8266\other') { New-Item -ItemType Directory -Force "$dir\$part" | Out-Null }

function Invoke-Tool([string]$Tool, [string[]]$Arguments) {
    & $Tool @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Tool failed" }
}

# No exceptions and no run-time types, as on the chip.
$flags = '/nologo', '/std:c++17', '/utf-8', '/permissive-', '/Zc:trigraphs', '/W4', '/WX', '/O1', '/GR-', '/D_HAS_EXCEPTIONS=0',
    '/DNOMINMAX', '/DWIN32_LEAN_AND_MEAN', '/MP2', '/c'
$flags += if ($Asan) { '/MD', '/fsanitize=address', '/Zi' } else { '/MT' }

$folders = "/I$PSScriptRoot\arduino", "/I$source", "/I$PSScriptRoot"

function Build([string]$Part, [string[]]$Files, [string[]]$More = $folders) {
    Invoke-Tool 'cl' ($flags + $More + "/Fo$dir\$Part\", "/Fd$dir\$Part.pdb" + $Files)
}

Build 'lib' "$source\otc\*.cpp"
$tests = (Get-ChildItem "$PSScriptRoot\test_*.cpp").FullName
Build 'test' ($tests + "$PSScriptRoot\fake_board.cpp" + "$PSScriptRoot\windows_crypto.cpp")
Invoke-Tool 'link' '/nologo', '/debug', "/out:$dir\node_tests.exe", "$dir\lib\*.obj", "$dir\test\*.obj", 'bcrypt.lib'
if ($Asan) { Copy-Item "$env:VCToolsInstallDir\bin\Hostx64\x86\clang_rt.asan_dynamic-i386.dll" $dir }
Invoke-Tool "$dir\node_tests.exe" @()

foreach ($chip in 'esp32', 'esp8266') {
    $fake = "$PSScriptRoot\fake"
    $helpers = 'test_main.cpp', 'fake_board.cpp', 'windows_crypto.cpp' | ForEach-Object { "$PSScriptRoot\$_" }
    $own = "$source\OtcNode.cpp", "$source\chip\*.cpp", "$source\$chip\*.cpp", "$fake\$chip\chip.cpp",
        "$PSScriptRoot\chip\test_$chip.cpp", "$PSScriptRoot\chip\test_connection.cpp", "$PSScriptRoot\chip\sketches.cpp"
    $more = "/D$($chip.ToUpper())", "/I$fake\$chip", "/I$fake\config", "/I$source", "/I$PSScriptRoot"
    Build $chip $own $more
    Build $chip $helpers
    # The portable part once more, behind the macros of the core.
    Build $chip "$source\otc\*.cpp" ($more + "/FI$fake\$chip\Arduino.h")
    Invoke-Tool 'link' '/nologo', '/debug', "/out:$dir\$chip.exe", "$dir\$chip\*.obj", 'bcrypt.lib'
    Invoke-Tool "$dir\$chip.exe" @()
    # The branches that this build has left out: the pins of other chips, the second heap.
    Build "$chip\other" ("$source\$chip\*.cpp", "$PSScriptRoot\chip\sketches.cpp") ($more + '/DFAKE_ESP32S3' + '/DUMM_HEAP_IRAM')
}

if ($HostBoard) {
    Build 'host' "$PSScriptRoot\host_board.cpp", "$PSScriptRoot\windows_crypto.cpp"
    Invoke-Tool 'link' '/nologo', '/debug', "/out:$dir\host_board.exe", "$dir\lib\*.obj", "$dir\host\*.obj",
        'ws2_32.lib', 'bcrypt.lib', 'winhttp.lib', 'crypt32.lib'
    Write-Output "built $dir\host_board.exe"
}
