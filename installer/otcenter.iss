; The setup of OTCenter for Inno Setup 7. build.ps1 collects the files and calls the compiler.
; Everything about the two services is done by the programs themselves (`service install`,
; `service remove`); their exit codes are in crates/otc-service/src/failed.rs.
;
; Exit codes of its own: 10 when the server does not run, 11 when the new server did not start
; and the earlier version is back. /UPDATE is only for the helper that starts this setup by
; itself (crates/otc-card/src/update.rs).

#if Ver < EncodeVer(7, 0, 0)
  #error Inno Setup 7 gerekli. Inno Setup 7 is needed: https://jrsoftware.org/isdl.php
#endif
#ifndef AppVersion
  #error installer\build.ps1 ile derleyin. Build with installer\build.ps1
#endif
#define AppGuid "{1AB6D3F8-1761-4928-ACF1-D6C551B6CAD0}"

[Setup]
; Never change the id: updates and the removal find the installation by it.
AppId={{#AppGuid}
AppName=OTCenter
AppVersion={#AppVersion}
AppVerName=OTCenter {#AppVersion}
AppPublisher=Ubden®
AppPublisherURL=https://www.ubden.com
AppSupportURL=https://www.ubden.com
AppUpdatesURL=https://github.com/ubden/otcenter/releases
AppContact=support@ubden.com
AppCopyright=AGPL-3.0-or-later
VersionInfoVersion={#AppVersion}
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
PrivilegesRequired=admin
; Fixed: whoever can change the programs gets the rights of the services.
DefaultDirName={commonpf}\OTCenter
DisableDirPage=yes
DisableProgramGroupPage=yes
; One page with one button. No licence page: nobody has to accept the AGPL to use a program.
DisableReadyPage=yes
; The language of the region counts, as in the program: many servers in Turkey have an
; English Windows.
LanguageDetectionMethod=locale
ShowLanguageDialog=no
WizardStyle=modern dynamic
SetupIconFile=..\crates\otc-desktop\icon\otcenter.ico
; Both made by crates/otc-desktop/icon/make.mjs
WizardSmallImageFile=mark.png
WizardSmallImageFileDynamicDark=mark.png
UninstallDisplayIcon={app}\otcenter-desktop.exe
UninstallDisplayName=OTCenter
SetupMutex=OTCenterSetup,Global\OTCenterSetup
; No AppMutex and no Restart Manager: [Code] closes the window itself, and a card that is
; being written must never be interrupted.
CloseApplications=no
RestartIfNeededByRun=no
SetupLogging=yes
UninstallLogging=yes
Compression=lzma2/max
SolidCompression=yes
OutputDir=out
OutputBaseFilename=OTCenter-{#AppVersion}-setup
#ifdef Sign
; build.ps1 names the command; it has already signed the programs.
SignTool=otcenter
#endif

[Languages]
; The first one is for everybody whose language is not here.
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"

[Messages]
en.WizardSelectTasks=Install OTCenter
tr.WizardSelectTasks=OTCenter kurulumu
en.SelectTasksDesc=Version {#AppVersion} · Ubden® · www.ubden.com
tr.SelectTasksDesc=Sürüm {#AppVersion} · Ubden® · www.ubden.com
en.SelectTasksLabel2=OTCenter will be installed and then starts together with Windows, also when nobody is logged in. Click Install.%n%nOTCenter is free software under the AGPL-3.0; the licence is in the program folder.
tr.SelectTasksLabel2=OTCenter kurulacak ve bundan sonra Windows ile birlikte, kimse oturum açmasa da başlayacak. Kur düğmesine basın.%n%nOTCenter, AGPL-3.0 lisanslı özgür yazılımdır; lisans metni program klasöründedir.

[CustomMessages]
en.DesktopIcon=Icon on the desktop
tr.DesktopIcon=Masaüstüne simge koy
en.Firewall=Let the Windows firewall allow other computers (private and domain networks). OTCenter itself stays closed to them until you open it in its settings.
tr.Firewall=Windows güvenlik duvarında diğer bilgisayarlara izin ver (özel ağ ve etki alanı). OTCenter'ın kendisi, siz ayarlarından açana kadar onlara kapalı kalır.
en.Open=Open OTCenter
tr.Open=OTCenter'ı aç
en.Starting=Starting the OTCenter service, this can take a few minutes...
tr.Starting=OTCenter hizmeti başlatılıyor, birkaç dakika sürebilir...
en.Newer=A newer OTCenter (%1) is installed on this computer. This setup brings %2.%n%nAn older version may not be able to read the data of the newer one. Nothing was changed.
tr.Newer=Bu bilgisayarda daha yeni bir OTCenter (%1) kurulu. Bu dosya %2 sürümünü kurar.%n%nEski sürüm, yeni sürümün verilerini okuyamayabilir. Hiçbir şey değiştirilmedi.
en.OldData=There is data of an earlier OTCenter on this computer:%n%1%n%nIt will be used, with its users and passwords. If you do not know where it comes from, press Cancel.
tr.OldData=Bu bilgisayarda daha önceki bir OTCenter'ın verileri var:%n%1%n%nKullanıcıları ve parolalarıyla birlikte bu veriler kullanılacak. Nereden geldiğini bilmiyorsanız İptal'e basın.
en.WindowOpen=The window of OTCenter is still open. Close it and try again.
tr.WindowOpen=OTCenter penceresi hâlâ açık. Kapatıp yeniden deneyin.
en.CardBusy=OTCenter is still working on a memory card. Wait until it has finished and try again. Do not remove the card and do not end the program.
tr.CardBusy=OTCenter hâlâ bir hafıza kartıyla çalışıyor. Bitmesini bekleyip yeniden deneyin. Kartı çıkarmayın, programı zorla kapatmayın.
en.FileBusy=This program is still running. Close it and try again:%n%1
tr.FileBusy=Bu program hâlâ çalışıyor. Kapatıp yeniden deneyin:%n%1
en.KeepFailed=The installed version could not be copied, and without a copy there is no way back. Nothing was changed. Is there room on the disk?%n%1
tr.KeepFailed=Kurulu sürümün kopyası alınamadı; kopya olmadan geri dönülemez. Hiçbir şey değiştirilmedi. Diskte yer var mı?%n%1
en.WentBack=OTCenter %1 did not start on this computer. The earlier version %2 is back in its place and running.
tr.WentBack=OTCenter %1 bu bilgisayarda başlamadı. Önceki sürüm %2 yerine geri kondu ve çalışıyor.
en.ServerFailed=The files are installed, but the OTCenter service does not run (code %1).%n%n%2
tr.ServerFailed=Dosyalar kuruldu, ama OTCenter hizmeti çalışmıyor (kod %1).%n%n%2
en.CardFailed=OTCenter is installed, but the helper for memory cards is not (code %1). Everything else works.%n%n%2
tr.CardFailed=OTCenter kuruldu, ama hafıza kartı yardımcısı kurulamadı (kod %1). Diğer her şey çalışır.%n%n%2
en.FirewallFailed=The rule for the Windows firewall could not be made (code %1). OTCenter works on this computer.
tr.FirewallFailed=Windows güvenlik duvarı kuralı eklenemedi (kod %1). OTCenter bu bilgisayarda çalışır.
en.RemoveFailed=A service of OTCenter could not be removed (code %1). Nothing was deleted.%n%n%2
tr.RemoveFailed=OTCenter hizmetlerinden biri kaldırılamadı (kod %1). Hiçbir dosya silinmedi.%n%n%2
en.KeepH=What about your data?
tr.KeepH=Verileriniz ne olsun?
en.KeepP=The programs of your devices, their history, the backups and the settings are in:%n%1
tr.KeepP=Cihazlarınızın programları, geçmişleri, yedekler ve ayarlar şu klasörde:%n%1
en.Keep=Keep the data%nA later installation goes on with it.
tr.Keep=Veriler kalsın%nSonraki kurulum kaldığı yerden sürer.
en.Delete=Delete the data
tr.Delete=Verileri sil
en.DeleteSure=Everything in this folder will be deleted for good, with all programs and backups in it:%n%1%n%nBackups in other places and second copies stay. Delete it?
tr.DeleteSure=Bu klasördeki her şey, içindeki bütün programlar ve yedeklerle birlikte kalıcı olarak silinecek:%n%1%n%nBaşka yerdeki yedekler ve ikinci kopyalar durur. Silinsin mi?
en.DeleteFailed=Not everything could be deleted. Look into this folder:%n%1
tr.DeleteFailed=Her şey silinemedi. Bu klasöre bakın:%n%1

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIcon}"
Name: "firewall"; Description: "{cm:Firewall}"; Flags: unchecked

[Files]
Source: "out\files\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; Without the address: the window asks the installed service for it.
Name: "{commonprograms}\OTCenter"; Filename: "{app}\otcenter-desktop.exe"
Name: "{commondesktop}\OTCenter"; Filename: "{app}\otcenter-desktop.exe"; Tasks: desktopicon

[UninstallDelete]
; Made by [Code], and by the helper for the setup of an update
Type: filesandordirs; Name: "{app}\previous"
Type: filesandordirs; Name: "{app}\update"

[Run]
; As the person who started the setup, not with its rights.
Filename: "{app}\otcenter-desktop.exe"; Description: "{cm:Open}"; Flags: postinstall nowait skipifsilent runasoriginaluser

[Code]
const
  Server = 'OTCenter';
  Cards = 'OTCenterCard';
  UsualAddress = '127.0.0.1:8470';
  WM_CLOSE = $0010;
  { Of sc.exe }
  ServiceMissing = 1060;
  ServiceNotRunning = 1062;
  { Exit codes of a silent setup: the server does not run; the earlier version is back }
  NotRunning = 10;
  EarlierIsBack = 11;
  { Of `service install`: it accepted the data, but the server did not start }
  NoStart = 7;
  About = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#AppGuid}_is1';

var
  { Started by the helper, where nobody sees a window or answers a question }
  IsUpdate: Boolean;
  { The version that was there before this setup }
  Installed: String;
  { As the services are registered now, so that an update changes none of it }
  DataDir, Backups, Address: String;
  { Stopped by this setup, and not started again yet }
  ServerStopped: Boolean;
  { The files are being replaced, and no new server has been tried yet }
  Replacing: Boolean;
  ServerWrong, WentBack, DeleteData: Boolean;

{ ---- What is there ---- }

function NextWord(var Line: String): String;
var
  C: Char;
  Inside: Boolean;
begin
  Result := '';
  Inside := False;
  Line := TrimLeft(Line);
  while Line <> '' do begin
    C := Line[1];
    Delete(Line, 1, 1);
    if C = '"' then
      Inside := not Inside
    else if (C = ' ') and not Inside then
      Exit
    else
      Result := Result + C;
  end;
end;

function ServiceLine(const Service: String): String;
begin
  Result := '';
  RegQueryStringValue(HKLM, 'SYSTEM\CurrentControlSet\Services\' + Service, 'ImagePath', Result);
end;

function ProgramOf(const Service: String): String;
var
  Line: String;
begin
  Line := ServiceLine(Service);
  Result := NextWord(Line);
end;

function OptionOf(const Service, Name, Usual: String): String;
var
  Line: String;
begin
  Result := Usual;
  Line := ServiceLine(Service);
  while Line <> '' do
    if NextWord(Line) = Name then begin
      Result := RemoveBackslashUnlessRoot(NextWord(Line));
      Exit;
    end;
end;

procedure ReadServices;
begin
  DataDir := OptionOf(Server, '--data', ExpandConstant('{commonappdata}\OTCenter'));
  { For a computer where another program has the usual port: setup.exe /LISTEN=127.0.0.1:9000 }
  Address := OptionOf(Server, '--listen', ExpandConstant('{param:LISTEN|' + UsualAddress + '}'));
  Backups := OptionOf(Cards, '--backups', DataDir + '\backups');
end;

function HasData: Boolean;
begin
  Result := FileExists(DataDir + '\otcenter.db') or FileExists(DataDir + '\master.key');
end;

{ ---- Other programs ---- }

{ The last backslash would otherwise take the quotation mark behind it along. }
function Quoted(const Path: String): String;
begin
  Result := Path;
  if (Result <> '') and (Result[Length(Result)] = '\') then
    Result := Result + '\';
  Result := '"' + Result + '"';
end;

function Quiet(const Name, Params: String): Integer;
begin
  if not Exec(ExpandConstant('{sys}\') + Name, Params, '', SW_HIDE, ewWaitUntilTerminated, Result) then
    Result := -1;
  Log(Format('%s %s: %d', [Name, Params, Result]));
end;

{ Runs a program of OTCenter. It says everything twice, first in Turkish, one line each. }
function Ask(const Name, Params: String; var Words: String): Integer;
var
  Output: TExecOutput;
  I: Integer;
begin
  Words := '';
  try
    if not ExecAndCaptureOutput(ExpandConstant('{app}\') + Name, Params, '', SW_SHOWNORMAL,
      ewWaitUntilTerminated, Result, Output) then begin
      Words := SysErrorMessage(Result);
      Result := -1;
    end;
  except
    Words := GetExceptionMessage;
    Result := -1;
  end;
  Log(Format('%s %s: %d', [Name, Params, Result]));
  for I := 0 to GetArrayLength(Output.StdOut) - 1 do
    Log(Output.StdOut[I]);
  for I := 0 to GetArrayLength(Output.StdErr) - 1 do begin
    Log(Output.StdErr[I]);
    if (GetArrayLength(Output.StdErr) mod 2 <> 0) or ((I mod 2 = 0) = (ActiveLanguage = 'tr')) then
      Words := Words + Output.StdErr[I] + #13#10;
  end;
end;

{ The backup folder that is chosen in the data. The helper for cards works with no other one. }
function ChosenBackups: String;
var
  Output: TExecOutput;
  Code: Integer;
begin
  Result := Backups;
  try
    if ExecAndCaptureOutput(ExpandConstant('{app}\otcenter.exe'), '--data ' + Quoted(DataDir) + ' service backups',
      '', SW_SHOWNORMAL, ewWaitUntilTerminated, Code, Output) then
      if (Code = 0) and (GetArrayLength(Output.StdOut) > 0) then
        Result := Output.StdOut[0];
  except
    Log(GetExceptionMessage);
  end;
  Log('Backup folder: ' + Result);
end;

{ Windows does not let anybody write to a program that runs. }
function IsBusy(const Path: String): Boolean;
var
  Stream: TFileStream;
begin
  Result := False;
  if FileExists(Path) then
    try
      Stream := TFileStream.Create(Path, fmOpenReadWrite or fmShareExclusive);
      Stream.Free;
    except
      Result := True;
    end;
end;

function IsRunning(const Name: String): Boolean;
begin
  Result := IsBusy(ExpandConstant('{app}\') + Name);
end;

{ ---- The way back ---- }

{ Where the programs lie that were there before this setup }
function Earlier(const Name: String): String;
begin
  Result := ExpandConstant('{app}\previous\') + Name;
end;

{ After a setup that could not finish its way back, the server runs from there. }
function RunsEarlier: Boolean;
begin
  Result := SameText(ProgramOf(Server), Earlier('otcenter.exe'));
end;

function FilesIn(const Folder: String): TArrayOfString;
var
  Found: TFindRec;
  Count: Integer;
begin
  Count := 0;
  SetArrayLength(Result, 0);
  if FindFirst(Folder + '\*', Found) then
    try
      repeat
        if Found.Attributes and FILE_ATTRIBUTE_DIRECTORY = 0 then begin
          Count := Count + 1;
          SetArrayLength(Result, Count);
          Result[Count - 1] := Found.Name;
        end;
      until not FindNext(Found);
    finally
      FindClose(Found);
    end;
end;

{ Copies the programs that are there. They also stay where they are, so that the server can be
  started at any moment. Returns why that is not possible. }
function KeepEarlier: String;
var
  Names: TArrayOfString;
  I: Integer;
begin
  Result := '';
  { What lies in the usual place then has never worked. }
  if RunsEarlier then
    Exit;
  Names := FilesIn(ExpandConstant('{app}\previous'));
  { A window that is still open since the last update keeps its file. }
  for I := 0 to GetArrayLength(Names) - 1 do
    DeleteFile(Earlier(Names[I]));
  if not FileExists(ExpandConstant('{app}\otcenter.exe')) then
    Exit;
  ForceDirectories(ExpandConstant('{app}\previous'));
  Names := FilesIn(ExpandConstant('{app}'));
  for I := 0 to GetArrayLength(Names) - 1 do
    { Not the part of Windows for the removal, unins000.exe and its data }
    if Pos('unins', Lowercase(Names[I])) <> 1 then
      if not CopyFile(ExpandConstant('{app}\') + Names[I], Earlier(Names[I]), False) then begin
        Result := FmtMessage(CustomMessage('KeepFailed'), [Names[I]]);
        Exit;
      end;
end;

{ Clears the place of a program that may still be running: Windows lets it be renamed, and what
  is open goes on with it. }
function SetAside(const Name: String): Boolean;
var
  Path: String;
  I: Integer;
begin
  Path := ExpandConstant('{app}\') + Name;
  Result := not FileExists(Path);
  I := 0;
  while not Result and (I < 100) do begin
    I := I + 1;
    { Not when there is such a file already }
    Result := RenameFile(Path, Earlier(Format('%s.%d.old', [Name, I])));
  end;
  Log(Format('%s set aside %d: %d', [Name, I, Ord(Result)]));
end;

{ Puts the earlier programs into their place again. }
function PutBack: Boolean;
var
  Names: TArrayOfString;
  Path: String;
  I: Integer;
begin
  Result := True;
  Names := FilesIn(ExpandConstant('{app}\previous'));
  for I := 0 to GetArrayLength(Names) - 1 do
    if not SameText(ExtractFileExt(Names[I]), '.old') then begin
      Path := ExpandConstant('{app}\') + Names[I];
      if not CopyFile(Earlier(Names[I]), Path, False) then
        { The new one may not have ended yet. }
        if not SetAside(Names[I]) or not CopyFile(Earlier(Names[I]), Path, False) then begin
          Log('Cannot put back ' + Path);
          Result := False;
        end;
    end;
end;

{ Whether the server that was there is another one than the new one. }
function HasEarlier: Boolean;
begin
  Result := FileExists(Earlier('otcenter.exe'));
  if Result then
    try
      Result := GetSHA256OfFile(Earlier('otcenter.exe')) <> GetSHA256OfFile(ExpandConstant('{app}\otcenter.exe'));
    except
      { A virus protection has taken the new one away, or something like that. }
      Log(GetExceptionMessage);
    end;
end;

{ What Windows shows in its list of programs, and what the next setup compares itself with }
procedure ListEarlier;
var
  Version: Int64;
  Major, Minor, Revision, Build: Word;
begin
  if not StrToVersion(Installed, Version) then
    Exit;
  UnpackVersionComponents(Version, Major, Minor, Revision, Build);
  RegWriteStringValue(HKLM, About, 'DisplayVersion', Installed);
  RegWriteDWordValue(HKLM, About, 'MajorVersion', Major);
  RegWriteDWordValue(HKLM, About, 'MinorVersion', Minor);
  RegWriteDWordValue(HKLM, About, 'VersionMajor', Major);
  RegWriteDWordValue(HKLM, About, 'VersionMinor', Minor);
end;

{ The new server does not work on this computer: `service install` has ended with this code.
  Returns whether the earlier one does its work again. }
function GoBack(const Params: String; Code: Integer): Boolean;
var
  Words: String;
begin
  Result := False;
  { It has registered the earlier server where that lies now, and has put its database back. Or
    Windows could not run the new program at all, and then nothing has changed. In any other case
    the new one stays: the earlier one could not read the data any more. }
  if not RunsEarlier and (Code >= 0) then
    Exit;
  { When this fails the earlier server goes on where it lies now. }
  if not PutBack then
    Exit;
  Result := Ask('otcenter.exe', Params, Words) = 0;
  if Result then
    ListEarlier;
end;

{ The window ends the server that it has started itself, which takes up to 20 seconds. It
  may also ask the person something first. }
function CloseWindow: Boolean;
var
  Window: HWND;
  I: Integer;
begin
  Window := FindWindowByClassName('OTCenter ' + Address);
  if Window <> 0 then
    PostMessage(Window, WM_CLOSE, 0, 0);
  for I := 1 to 80 do begin
    Result := not CheckForMutexes('Local\OTCenter ' + Address) and not IsRunning('otcenter-desktop.exe');
    if Result or (Window = 0) then
      Exit;
    Sleep(500);
  end;
end;

function HasEnded(const Service, Name: String): Boolean;
begin
  Result := not IsRunning(Name);
  if Result and SameText(ProgramOf(Service), Earlier(Name)) then
    Result := not IsBusy(Earlier(Name));
end;

{ Stops a service and waits until its program can be replaced. }
function StopService(const Service, Name: String): Boolean;
var
  Code, I, Last: Integer;
begin
  Code := Quiet('sc.exe', 'stop ' + Service);
  if (Service = Server) and (Code = 0) then
    ServerStopped := True;
  Last := 120;
  if (Code = ServiceMissing) or (Code = ServiceNotRunning) then
    Last := 10;
  for I := 1 to Last do begin
    Result := HasEnded(Service, Name);
    if Result then
      Exit;
    Sleep(500);
    { A service that is just starting takes no order. }
    if I mod 10 = 0 then
      if (Quiet('sc.exe', 'stop ' + Service) = 0) and (Service = Server) then
        ServerStopped := True;
  end;
end;

{ Nobody watches the plant while a message waits for an answer. When this fails, the end of the
  setup tries it once more. }
procedure StartAgain;
begin
  if ServerStopped then
    ServerStopped := Quiet('sc.exe', 'start ' + Server) <> 0;
end;

function FirewallRule: String;
begin
  Result := 'name="OTCenter" dir=in protocol=TCP program="' + ExpandConstant('{app}\otcenter.exe') + '"';
end;

procedure CloseFirewall;
begin
  { 1 when there is no such rule }
  Quiet('netsh.exe', 'advfirewall firewall delete rule ' + FirewallRule);
end;

{ ---- Setup ---- }

function InitializeSetup: Boolean;
var
  There, Here: Int64;
  IsKnown: Boolean;
  I: Integer;
begin
  Result := True;
  for I := 1 to ParamCount do
    IsUpdate := IsUpdate or SameText(ParamStr(I), '/UPDATE');
  ReadServices;
  IsKnown := RegQueryStringValue(HKLM, About, 'DisplayVersion', Installed);
  if IsKnown and StrToVersion(Installed, There) and StrToVersion('{#AppVersion}', Here)
    and (ComparePackedVersion(There, Here) > 0) then begin
    SuppressibleMsgBox(FmtMessage(CustomMessage('Newer'), [Installed, '{#AppVersion}']), mbError, MB_OK, IDOK);
    Result := False;
  end else if not IsKnown and (ServiceLine(Server) = '') and HasData then
    { Everybody may make folders below ProgramData, so this need not be ours. }
    Result := SuppressibleMsgBox(FmtMessage(CustomMessage('OldData'), [DataDir]),
      mbConfirmation, MB_OKCANCEL, IDOK) = IDOK;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpSelectTasks then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall)
  else if CurPageID = wpFinished then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonFinish)
  else
    WizardForm.NextButton.Caption := SetupMessage(msgButtonNext);
  if (CurPageID = wpFinished) and WentBack then
    WizardForm.FinishedLabel.Caption := FmtMessage(CustomMessage('WentBack'), ['{#AppVersion}', Installed]);
end;

{ Ends all programs and returns why that is not possible. What only a person can end comes
  before the server, and the card before that: while it is being written, everything stays as
  it is. An update leaves the window and the bridge open. }
function EndPrograms: String;
begin
  Result := '';
  if not IsUpdate and not CloseWindow then
    Result := CustomMessage('WindowOpen')
  else if not IsUpdate and IsRunning('otcenter-bridge.exe') then
    Result := FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter-bridge.exe')])
  else if not StopService(Cards, 'otcenter-card.exe') then
    Result := CustomMessage('CardBusy')
  else if not StopService(Server, 'otcenter.exe') then
    Result := FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter.exe')])
  { Until its end the server can have started the helper for cards once more. }
  else if not StopService(Cards, 'otcenter-card.exe') then
    Result := CustomMessage('CardBusy')
  else if not IsUpdate and IsRunning('otcenter-bridge.exe') then
    Result := FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter-bridge.exe')]);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := KeepEarlier;
  if Result = '' then
    Result := EndPrograms;
  if Result <> '' then begin
    StartAgain;
    Exit;
  end;
  Replacing := True;
  { Also when they do not run, because somebody could start them in the next seconds. }
  if IsUpdate then begin
    SetAside('otcenter-desktop.exe');
    SetAside('otcenter-bridge.exe');
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
  Params, Way, Words: String;
  IsBack: Boolean;
begin
  if CurStep <> ssPostInstall then
    Exit;
  { From here on the way back leads over `service install`. }
  Replacing := False;
  WizardForm.StatusLabel.Caption := CustomMessage('Starting');
  CloseFirewall;
  if WizardIsTaskSelected('firewall') then begin
    Code := Quiet('netsh.exe', 'advfirewall firewall add rule ' + FirewallRule + ' action=allow profile=domain,private');
    if Code <> 0 then
      SuppressibleMsgBox(FmtMessage(CustomMessage('FirewallFailed'), [IntToStr(Code)]), mbError, MB_OK, IDOK);
  end;
  Params := '--data ' + Quoted(DataDir) + ' service install --listen ' + Address;
  if HasEarlier then
    Way := ' --earlier ' + Quoted(Earlier('otcenter.exe'));
  Code := Ask('otcenter.exe', Params + Way, Words);
  IsBack := False;
  if (Code <> 0) and (Way <> '') then
    IsBack := GoBack(Params, Code);
  { After a removal that has left the data here. The next setup keeps what is registered now, so
    it has to be right also when only the port was taken. }
  if ((Code = 0) or (Code = NoStart)) and (ServiceLine(Cards) = '') then
    Backups := ChosenBackups;
  if Code = 0 then
    ServerStopped := False
  else if IsBack then begin
    WentBack := True;
    ServerStopped := False;
    SuppressibleMsgBox(FmtMessage(CustomMessage('WentBack'), ['{#AppVersion}', Installed]) + #13#10#13#10 + Words,
      mbError, MB_OK, IDOK);
  end else begin
    ServerWrong := True;
    { The command found the server stopped, so it does not start it again itself. }
    StartAgain;
    SuppressibleMsgBox(FmtMessage(CustomMessage('ServerFailed'), [IntToStr(Code), Words]), mbError, MB_OK, IDOK);
  end;
  Code := Ask('otcenter-card.exe', 'service install --data ' + Quoted(DataDir) + ' --backups ' + Quoted(Backups), Words);
  if Code <> 0 then
    SuppressibleMsgBox(FmtMessage(CustomMessage('CardFailed'), [IntToStr(Code), Words]), mbError, MB_OK, IDOK);
end;

function GetCustomSetupExitCode: Integer;
begin
  Result := 0;
  if ServerWrong then
    Result := NotRunning
  else if WentBack then
    Result := EarlierIsBack;
end;

{ An update that was given up or has failed leaves the server as it was. }
procedure DeinitializeSetup;
begin
  if Replacing then
    PutBack;
  StartAgain;
end;

{ ---- Removal ---- }

procedure GiveUp(const Text: String);
begin
  SuppressibleMsgBox(Text, mbError, MB_OK, IDOK);
  Abort;
end;

procedure RemoveService(const Name: String);
var
  Code: Integer;
  Words: String;
begin
  if not FileExists(ExpandConstant('{app}\') + Name) then
    Exit;
  Code := Ask(Name, 'service remove', Words);
  if Code <> 0 then
    GiveUp(FmtMessage(CustomMessage('RemoveFailed'), [IntToStr(Code), Words]));
end;

{ Nobody is asked during a silent removal, and then the data stays. }
procedure AskAboutData;
begin
  if UninstallSilent or not HasData or (Length(DataDir) <= 3) then
    Exit;
  if TaskDialogMsgBox(CustomMessage('KeepH'), FmtMessage(CustomMessage('KeepP'), [DataDir]), mbConfirmation,
    MB_YESNO, [CustomMessage('Keep'), CustomMessage('Delete')], 0) <> IDNO then
    Exit;
  DeleteData := MsgBox(FmtMessage(CustomMessage('DeleteSure'), [DataDir]), mbCriticalError,
    MB_YESNO or MB_DEFBUTTON2) = IDYES;
end;

{ A window or a bridge that is open since before an update }
procedure CheckEarlier;
var
  Names: TArrayOfString;
  I, Wait: Integer;
begin
  Names := FilesIn(ExpandConstant('{app}\previous'));
  { A window that has just been closed needs a moment for its end. }
  Wait := 10;
  for I := 0 to GetArrayLength(Names) - 1 do
    if SameText(ExtractFileExt(Names[I]), '.old') then
      while IsBusy(Earlier(Names[I])) do begin
        if Wait = 0 then
          GiveUp(FmtMessage(CustomMessage('FileBusy'), [Earlier(Names[I])]));
        Wait := Wait - 1;
        Sleep(500);
      end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then begin
    ReadServices;
    if not CloseWindow then
      GiveUp(CustomMessage('WindowOpen'));
    if IsRunning('otcenter-bridge.exe') then
      GiveUp(FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter-bridge.exe')]));
    CheckEarlier;
    { Before the helper for cards is stopped: while a question is open, the server could start it
      again. }
    AskAboutData;
    if not StopService(Cards, 'otcenter-card.exe') then
      GiveUp(CustomMessage('CardBusy'));
    RemoveService('otcenter-card.exe');
    RemoveService('otcenter.exe');
    { The service is gone; this waits for the end of its program. }
    if not StopService(Server, 'otcenter.exe') then
      GiveUp(FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter.exe')]));
    CloseFirewall;
  end else if (CurUninstallStep = usPostUninstall) and DeleteData then begin
    { The place of the window and the like, only of the person who removes OTCenter }
    DelTree(ExpandConstant('{localappdata}\OTCenter'), True, True, True);
    if not DelTree(DataDir, True, True, True) then
      MsgBox(FmtMessage(CustomMessage('DeleteFailed'), [DataDir]), mbError, MB_OK);
  end;
end;
