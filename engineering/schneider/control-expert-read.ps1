# Turns a stored project of Control Expert (Unity Pro) into its open format, or reads the application of a Modicon controller through it.
#
# Needs   EcoStruxure Control Expert or Unity Pro with its licence, on this computer; the 32-bit PowerShell, because the COM server
#         PSBroker.PServerBroker.1 is registered for 32-bit programs. The first author named below used versions 14.0 and 16.4.
# Set up  otcenter-bridge tool add "Control Expert export" --for export --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\control-expert-read.ps1" -Action export -Project "{project}" -Folder "{folder}"
#         otcenter-bridge tool add "Control Expert read" --for read --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\control-expert-read.ps1" -Action upload -Project "D:\Projects\{extra}.stu" -Address "{address}" -Folder "{folder}"
#         For "read" the field of the device for {extra} names a project for the same family of controller; it is opened as a copy.
#         -Driver "TCPIP"  the medium as this version spells it (version 16 is said to call it "Modbus TCP"); without it the one of the
#                          project is used.
#         User name and password of the device are the user profile of Control Expert, if its security asks for one.
# Leaves  "export": one .xef for each .stu, .sta, .xef or .zef file, for an M580 also the .zef. "upload": application.sta
# Exit    0 done, 3 protected, 4 no answer, 1 every other failure
#
# It only reads. "upload" connects as "secondary", which reserves nothing, and sends no command. It ends with 0 only if Control Expert
# says after the transfer that the copy and the controller are equal. Protected sections stay as Control Expert exports them; the flag
# for an export without encryption exists and is not used. Not for safety projects: the script cannot tell them.
#
# Sources No description of the maker was at hand. The calls come from the type library, as https://github.com/PBrunot/control-expert-mcp
#         (tools/pserver_installed_api.txt, src/control_expert_mcp/bridge.py) and https://github.com/jcostasuarez/controlexpert-com-mcp
#         list and use them. "export" is in use there; for "upload" both only show the call, not a run with a controller.
#         A script that loads is left out: nobody describes a load into a real controller through this interface.
#
# Not run with the maker's software yet.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][ValidateSet('export', 'upload')][string]$Action,
    [Parameter(Mandatory = $true)][string]$Project,
    [Parameter(Mandatory = $true)][string]$Folder,
    [string]$Address = '',
    [string]$Driver = ''
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false } catch { $null = $_ }      # what otcenter-bridge reads

function Stop-Run([int]$Code, [string]$Text) {
    [Console]::Error.WriteLine(($Text -replace '\s+', ' ').Trim())
    exit $Code
}

# The type library marks its methods as properties and the other way round, so every call allows both, as Visual Basic does it.
function Invoke-Member($Of, [string]$Name) {
    $plain = New-Object object[] $args.Count
    for ($i = 0; $i -lt $args.Count; $i++) { $plain[$i] = if ($null -eq $args[$i]) { $null } else { $args[$i].psobject.BaseObject } }
    $how = [Reflection.BindingFlags]'InvokeMethod, GetProperty, Public, Instance'
    try { $Of.GetType().InvokeMember($Name, $how, $null, $Of.psobject.BaseObject, $plain) }
    catch { throw "${Name}: $($_.Exception.GetBaseException().Message)" }
}

function New-Session([string]$Stu) {
    if ($env:OTC_USER) {
        if ($Stu) { return Invoke-Member $broker 'OpenApplicationWithProfile' $Stu $env:OTC_USER "$env:OTC_PASSWORD" }
        return Invoke-Member $broker 'NewApplicationWithProfile' $env:OTC_USER "$env:OTC_PASSWORD"
    }
    if ($Stu) { return Invoke-Member $broker 'OpenApplication' $Stu }
    Invoke-Member $broker 'NewApplication'
}

# Opens a copy, so that the file of the owner is neither locked nor changed. Gives back the session; the project is asked for once only,
# because a second request for write access is refused.
function Open-Copy([string]$Path) {
    $ending = [IO.Path]::GetExtension($Path).ToLower()
    if ($ending -notin '.stu', '.sta', '.xef', '.zef') { throw "no project of Control Expert: $Path" }
    $copy = Join-Path $temp ([Guid]::NewGuid().ToString('N') + $ending)
    Copy-Item -LiteralPath $Path -Destination $copy
    if ($ending -eq '.stu') { return New-Session $copy }
    $session = New-Session ''
    if ($ending -eq '.sta') { $null = Invoke-Member $session 'OpenArchive' $copy '' } else { $null = Invoke-Member $session 'ImportProject' $copy }
    $session
}

# 1 function blocks, 2 types, 4 subroutines, 128 configuration
$everything = 135

function Export-Project($Open, [string]$Target) {
    try { $null = Invoke-Member $Open 'Export' "$Target.xef" $everything }
    catch {
        # A project of an M580 is refused as .xef and given as .zef.
        $first = $_.Exception.Message
        Remove-Item -LiteralPath "$Target.xef" -ErrorAction SilentlyContinue
        try { $null = Invoke-Member $Open 'Export' "$Target.zef" $everything }
        catch { throw "neither .xef ($first) nor .zef ($($_.Exception.Message)) could be exported" }
        # A .zef is a ZIP file; the text inside it is what can be compared.
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [IO.Compression.ZipFile]::OpenRead("$Target.zef")
        try {
            $text = $zip.Entries | Where-Object { $_.Name -like '*.xef' } | Select-Object -First 1
            if ($text) { [IO.Compression.ZipFileExtensions]::ExtractToFile($text, "$Target.xef", $true) }
        }
        finally { $zip.Dispose() }
    }
    $made = Get-Item -LiteralPath "$Target.xef" -ErrorAction SilentlyContinue
    if (-not $made -or $made.Length -eq 0) { throw "Control Expert wrote no readable export of $(Split-Path $Target -Leaf)" }
}

if (-not (Test-Path -LiteralPath $Folder -PathType Container)) { Stop-Run 1 "-Folder does not exist: $Folder" }
$Folder = (Resolve-Path -LiteralPath $Folder).ProviderPath
if (-not (Test-Path -LiteralPath $Project)) { Stop-Run 1 "-Project does not exist: $Project" }
$Project = (Resolve-Path -LiteralPath $Project).ProviderPath
if ($Action -eq 'upload' -and -not $Address) { Stop-Run 1 'wrong use: -Address is missing' }

$temp = Join-Path ([IO.Path]::GetTempPath()) ('otc-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $temp
$code, $said, $app, $open, $connected = 0, '', $null, $null, $false
try {
    try { $broker = New-Object -ComObject 'PSBroker.PServerBroker.1' }
    catch { throw 'Control Expert is not installed here, or this is not the 32-bit PowerShell' }
    if ($Action -eq 'export') {
        if (Test-Path -LiteralPath $Project -PathType Container) {
            $root = $Project.TrimEnd('\')
            $files = @(Get-ChildItem -LiteralPath $root -Recurse -File | Where-Object { $_.Extension -in '.stu', '.sta' })
        }
        else { $files = @(Get-Item -LiteralPath $Project); $root = $files[0].DirectoryName.TrimEnd('\') }
        if (-not $files) { throw "no .stu or .sta under $Project" }
        foreach ($file in $files) {
            # The ending stays in the name: line1.stu and line1.sta may lie side by side.
            $target = Join-Path $Folder ($file.FullName.Substring($root.Length + 1))
            $null = New-Item -ItemType Directory -Path (Split-Path $target) -Force
            $app = Open-Copy $file.FullName
            Export-Project (Invoke-Member $app 'Project' 1) $target
            $null = Invoke-Member $app 'ProjectClose'
            $app = $null
        }
        $said = "$($files.Count) projects exported"
    }
    else {
        $app = Open-Copy $Project
        $open = Invoke-Member $app 'Project' 1
        if ($Driver) { $null = Invoke-Member $app 'SetPlcConnectionDriver' $Driver $open }
        $null = Invoke-Member $app 'SetPlcConnectionAddress' $Address $open
        # 0 = controller (1 would be the simulator), 2 = secondary: no reservation.
        try { $null = Invoke-Member $app 'TargetConnectionOpen' 0 '' 2 $open }
        catch { $code = 4; throw }
        $connected = $true
        $null = Invoke-Member $app 'TransferAllPLCToPC'
        # Without this question a transfer that did nothing would leave the copy of the old project here as if it came from the controller.
        if (-not [int](Invoke-Member $app 'IsTargetConnectedEqual')) { throw 'after the transfer Control Expert does not call the copy and the controller equal; nothing is kept' }
        $archive = Join-Path $Folder 'application.sta'
        $null = Invoke-Member $open 'SaveArchive' $archive
        $made = Get-Item -LiteralPath $archive -ErrorAction SilentlyContinue
        if (-not $made -or $made.Length -eq 0) { throw 'the application was read, but no archive was written' }
        $said = "application '$(Invoke-Member $open 'Name')' read, $($made.Length) bytes"
    }
}
catch {
    if ($code -eq 0) { $code = 1 }
    $said = $_.Exception.Message
    # The texts of errors are not documented and follow the language of Control Expert. Nothing was written, so 3 is safe.
    if ($said -match 'password|protected') { $code = 3 }
}
finally {
    if ($connected) { try { $null = Invoke-Member $app 'TargetConnectionClose' $open } catch { $null = $_ } }
    if ($app) { try { $null = Invoke-Member $app 'ProjectClose' } catch { $null = $_ } }
    $app = $open = $broker = $null
    [GC]::Collect(); [GC]::WaitForPendingFinalizers()
    Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue
}
if ($code -ne 0) { Stop-Run $code $said }
[Console]::Out.WriteLine($said)
exit 0
