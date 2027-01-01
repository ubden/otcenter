# Builds siemens-tia-read.exe and, with -WithDownload, siemens-tia-download.exe for one TIA Portal.
#
#   needs   Windows PowerShell 5.1 and .NET Framework 4.8 (its compiler is used, nothing is downloaded),
#           TIA Portal with the option "TIA Portal Openness"; run it on the engineering computer
#   use     powershell -NoProfile -ExecutionPolicy Bypass -File siemens-tia-build.ps1 -PublicApi "C:\Program Files\Siemens\Automation\Portal V21\PublicAPI\V21\net48" -Out C:\OTCenter\tools
#           up to V20 the folder is ...\Portal V20\PublicAPI\V20 and holds Siemens.Engineering.dll
#   source  https://docs.tia.siemens.cloud/r/en-us/v21.1/tia-portal-openness-api-for-automation-of-engineering-workflows/
#           pages "Configurations", "TIA Portal Openness firewall", "Information about installed TIA Portal Openness versions"
#
# Not run with the maker's software yet.
#
# The firewall of TIA Portal ties its permission to path, date and content of an exe. That is why these tools are an exe
# and not a script: a permission for powershell.exe would open TIA Portal to every script. The entry for an administrator is
# printed at the end; this script does not write into the registry. A new build makes the entry invalid.
param(
    [string]$PublicApi,
    [string]$Out,
    [switch]$WithDownload
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false) } catch { }

function Stop-Build([string]$Text) { [Console]::Error.WriteLine($Text); exit 1 }

if (-not $PublicApi -or -not $Out -or $args.Count) { Stop-Build 'use: siemens-tia-build.ps1 -PublicApi <folder of the Siemens assemblies> -Out <folder> [-WithDownload]' }
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $csc)) { Stop-Build "no C# compiler at $csc" }
if (-not (Test-Path -LiteralPath $PublicApi -PathType Container)) { Stop-Build "no such folder: $PublicApi" }
$PublicApi = (Resolve-Path -LiteralPath $PublicApi).ProviderPath.TrimEnd('\')

# One assembly up to V20, several from V21 on.
$found = @('Siemens.Engineering.dll', 'Siemens.Engineering.Base.dll', 'Siemens.Engineering.Step7.dll' |
    ForEach-Object { Join-Path $PublicApi $_ } | Where-Object { Test-Path -LiteralPath $_ })
if ($found.Count -eq 0) { Stop-Build "no Siemens.Engineering*.dll in $PublicApi" }

if (-not (Test-Path -LiteralPath $Out)) { New-Item -ItemType Directory -Path $Out | Out-Null }
$Out = (Resolve-Path -LiteralPath $Out).ProviderPath.TrimEnd('\')
$info = Join-Path $Out 'BuildInfo.cs'
# With a byte order mark: without it this compiler reads the file in the code page of Windows, and the path may hold any letter.
[IO.File]::WriteAllText($info, "namespace OtcTools { internal static class BuildInfo { internal const string PublicApi = @`"$PublicApi`"; } }`r`n", (New-Object Text.UTF8Encoding($true)))

try {
    $names = @('siemens-tia-read')
    if ($WithDownload) { $names += 'siemens-tia-download' }
    foreach ($name in $names) {
        $exe = Join-Path $Out "$name.exe"
        if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe }      # never leave an old one that looks new
        $arguments = @('/nologo', '/target:exe', '/platform:x64', '/optimize+', "/out:$exe", '/reference:Microsoft.CSharp.dll', '/reference:System.Core.dll')
        $arguments += $found | ForEach-Object { "/reference:$_" }
        $arguments += "$name.cs", 'siemens-tia-portal.cs', 'siemens-tia-common.cs' | ForEach-Object { Join-Path $PSScriptRoot $_ }
        $arguments += $info
        & $csc $arguments
        if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $exe)) { Stop-Build "$name.cs did not compile against $PublicApi" }

        $sha = [Security.Cryptography.SHA256]::Create()
        $hash = [Convert]::ToBase64String($sha.ComputeHash([IO.File]::ReadAllBytes($exe)))
        $date = (Get-Item -LiteralPath $exe).LastWriteTimeUtc.ToString('yyyy/MM/dd HH:mm:ss.fff', [Globalization.CultureInfo]::InvariantCulture)
        Write-Output "built $exe"
        Write-Output '  To allow it without the question on the screen, an administrator writes this key (V21 and later):'
        Write-Output "  HKLM\SOFTWARE\Siemens\Automation\Openness\AllowList\$name.exe\Entry"
        Write-Output "  up to V20: HKLM\SOFTWARE\Siemens\Automation\Openness\<version, such as 20.0>\Whitelist\$name.exe\Entry"
        Write-Output "    Path         REG_SZ  $exe"
        Write-Output "    DateModified REG_SZ  $date"
        Write-Output "    FileHash     REG_SZ  $hash"
    }
}
finally { Remove-Item -LiteralPath $info -ErrorAction SilentlyContinue }
exit 0
