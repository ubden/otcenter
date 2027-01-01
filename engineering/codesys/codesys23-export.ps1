# Exports projects of CODESYS V2.3 (.pro) to the text format of the program (.exp).
#
# Needs   the installed programming tool of version 2.3 (codesys.exe, also under the name of a maker who built on it). The script never
#         goes online. Not for projects of safety controllers.
# Set up  otcenter-bridge tool add "CODESYS V2.3 export" --for export -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\codesys23-export.ps1" -Exe "C:\Program Files (x86)\3S Software\CoDeSys V2.3\codesys.exe" -Project "{project}" -Folder "{folder}"
#         -Exe  the full path of codesys.exe on your computer; the folder above is only an example
# Leaves  one .exp file for each .pro file
# Exit    0 done, 3 the project asks for a password (told only by the words of the tool), 1 every other failure
#
# The project is opened as a copy. A project with a password is not exported: the tool takes a password only on its command line or in a
# command file, and both can be left behind for others to read. Export such a project by hand.
#
# Sources https://help.plc.abb.com/commandlinecommands.html (/batch, /noinfo, /out, /cmd) and
#         https://de.help.plc.abb.com/commanddile_cmdfile_commands.html (onerror, query, replace, file, project export). Both describe one
#         product that is built on V2.3; that the others take the same commands is a conclusion.
#
# Not run with the maker's software yet.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Project,
    [Parameter(Mandatory = $true)][string]$Folder
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false } catch { $null = $_ }      # what otcenter-bridge reads

function Stop-Run([int]$Code, [string]$Text) {
    [Console]::Error.WriteLine(($Text -replace '\s+', ' ').Trim())
    exit $Code
}

if (-not (Test-Path -LiteralPath $Exe -PathType Leaf)) { Stop-Run 1 "-Exe is not a file: $Exe" }
if (-not (Test-Path -LiteralPath $Folder -PathType Container)) { Stop-Run 1 "-Folder does not exist: $Folder" }
if (-not (Test-Path -LiteralPath $Project)) { Stop-Run 1 "-Project does not exist: $Project" }
$Folder = (Resolve-Path -LiteralPath $Folder).ProviderPath
$Project = (Resolve-Path -LiteralPath $Project).ProviderPath
if (Test-Path -LiteralPath $Project -PathType Container) {
    $root = $Project.TrimEnd('\')
    $files = @(Get-ChildItem -LiteralPath $root -Recurse -File | Where-Object { $_.Extension -eq '.pro' })
}
else { $files = @(Get-Item -LiteralPath $Project | Where-Object { $_.Extension -eq '.pro' }); $root = Split-Path $Project }
if (-not $files) { Stop-Run 1 "no .pro file: $Project" }

$temp = Join-Path ([IO.Path]::GetTempPath()) ('otc-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $temp
$code, $said = 0, ''
try {
    # The tool reads its command file in the code page of Windows.
    $ansi = [Text.Encoding]::Default
    if ($ansi.GetString($ansi.GetBytes($temp)) -cne $temp) { throw "the temporary folder has letters which a command file cannot hold: $temp" }
    foreach ($file in $files) {
        $copy, $made, $commands, $log = 'project.pro', 'project.exp', 'export.cmd.txt', 'messages.txt' | ForEach-Object { Join-Path $temp $_ }
        Remove-Item -LiteralPath $copy, $made, $commands, $log -Force -ErrorAction SilentlyContinue
        Copy-Item -LiteralPath $file.FullName -Destination $copy
        [IO.File]::WriteAllLines($commands, @('onerror break', 'query off cancel', 'replace yesall', "file open `"$copy`"", "project export `"$made`"", 'file close'), $ansi)
        $p = Start-Process -FilePath $Exe -PassThru -WorkingDirectory $temp -ArgumentList ('/batch /noinfo /out "{0}" /cmd "{1}"' -f $log, $commands)
        $null = $p.Handle      # without it Windows PowerShell forgets the exit code
        $p.WaitForExit()
        $result = Get-Item -LiteralPath $made -ErrorAction SilentlyContinue
        if ($p.ExitCode -ne 0 -or -not $result -or $result.Length -eq 0) {
            $words = if (Test-Path -LiteralPath $log) { [IO.File]::ReadAllText($log, $ansi) }
            if ($words -match 'password|passwort|kennwort') { $code = 3 }
            throw ('{0} was not exported (code 0x{1:X8}): {2}' -f $file.Name, $p.ExitCode, "$words".Substring([Math]::Max(0, "$words".Length - 200)))
        }
        $target = Join-Path $Folder ([IO.Path]::ChangeExtension($file.FullName.Substring($root.TrimEnd('\').Length + 1), '.exp'))
        $null = New-Item -ItemType Directory -Path (Split-Path $target) -Force
        Move-Item -LiteralPath $made -Destination $target
    }
    $said = "$($files.Count) projects exported"
}
catch { if ($code -eq 0) { $code = 1 }; $said = $_.Exception.Message }
finally { Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue }
if ($code -ne 0) { Stop-Run $code $said }
[Console]::Out.WriteLine($said)
exit 0
