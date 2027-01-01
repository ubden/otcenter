; The setup of OTCenter for Inno Setup 7. build.ps1 collects the files and calls the compiler.
; Everything about the two services and about the way back is done by the programs themselves;
; their exit codes are in crates/otc-service/src/failed.rs. In this order:
;   service keep       copies the installed programs to {app}\previous, if they have ever worked
;   service guard      starts the server again if this setup is ended before it does that itself
;   service hold       lets Windows start the copies while the files are replaced, so that there
;                      is a whole program at any moment, also after a power cut
;   service install    registers the new programs and goes back to the copies if they do not run
;   service put-back   brings the copies back to their usual place after that
; When this setup and the computer have gone off in the middle, the guard does the last step with
; service recover, if the new server never comes up.
;
; Exit codes of its own: 10 when the server does not run, 11 when the new server did not start
; and the earlier version is back and running. /UPDATE is only for the helper that starts this setup by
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
en.ServerWriting=OTCenter is still writing a program into a device. Wait until it has finished and try again. Do not end the program: the device would be left with half of it.
tr.ServerWriting=OTCenter hâlâ bir cihaza program yazıyor. Bitmesini bekleyip yeniden deneyin. Programı zorla kapatmayın, cihazda yarım program kalır.
en.FileBusy=This program is still running. Close it and try again:%n%1
tr.FileBusy=Bu program hâlâ çalışıyor. Kapatıp yeniden deneyin:%n%1
en.KeepFailed=The installed version could not be copied, and without a copy there is no way back. Nothing was changed. Is there room on the disk?%n%1
en.KeepUnknown=The installed version is too old to be updated by this setup. Nothing was changed. Remove it first and keep its data, then run this setup again.
tr.KeepUnknown=Kurulu sürüm bu kurulumla güncellenemeyecek kadar eski. Hiçbir şey değiştirilmedi. Önce onu kaldırın, verileri saklayın, sonra bu kurulumu yeniden çalıştırın.
tr.KeepFailed=Kurulu sürümün kopyası alınamadı; kopya olmadan geri dönülemez. Hiçbir şey değiştirilmedi. Diskte yer var mı?%n%1
en.HoldFailed=The way back to the installed version could not be prepared. Nothing was changed.%n%1
tr.HoldFailed=Kurulu sürüme dönüş yolu hazırlanamadı. Hiçbir şey değiştirilmedi.%n%1
en.WentBack=OTCenter %1 did not start on this computer. The earlier version %2 is back and running.
tr.WentBack=OTCenter %1 bu bilgisayarda başlamadı. Önceki sürüm %2 geri kondu ve çalışıyor.
en.BothFailed=OTCenter %1 did not start on this computer. The earlier version %2 is back, but it does not run either (code %3).%n%n%4
tr.BothFailed=OTCenter %1 bu bilgisayarda başlamadı. Önceki sürüm %2 geri kondu, ama o da çalışmıyor (kod %3).%n%n%4
en.ServerFailed=The files are installed, but the OTCenter service does not run (code %1).%n%n%2
tr.ServerFailed=Dosyalar kuruldu, ama OTCenter hizmeti çalışmıyor (kod %1).%n%n%2
en.CardFailed=OTCenter is installed, but the helper for memory cards is not (code %1). Everything else works.%n%n%2
tr.CardFailed=OTCenter kuruldu, ama hafıza kartı yardımcısı kurulamadı (kod %1). Diğer her şey çalışır.%n%n%2
en.FirewallFailed=The rule for the Windows firewall could not be made (code %1). OTCenter works on this computer.
tr.FirewallFailed=Windows güvenlik duvarı kuralı eklenemedi (kod %1). OTCenter bu bilgisayarda çalışır.
en.RemoveFailed=A service of OTCenter could not be removed (code %1). Nothing was deleted.%n%n%2
tr.RemoveFailed=OTCenter hizmetlerinden biri kaldırılamadı (kod %1). Hiçbir dosya silinmedi.%n%n%2
en.SetupOpen=A setup of OTCenter is open, or an update is being installed. Wait until it has finished and try again.
tr.SetupOpen=Bir OTCenter kurulumu açık ya da bir güncelleme kuruluyor. Bitmesini bekleyip yeniden deneyin.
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

[InstallDelete]
; Half copied by a setup that was ended by force
Type: files; Name: "{app}\is-*.tmp"

[UninstallDelete]
; Made by the programs themselves for an update
Type: filesandordirs; Name: "{app}\previous"
Type: filesandordirs; Name: "{app}\update"
Type: files; Name: "{app}\otcenter.worked"
Type: files; Name: "{app}\*.part"
Type: files; Name: "{app}\is-*.tmp"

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
  { It is starting or stopping already. }
  ServiceNotReady = 1061;
  { In halves of a second: 16 minutes for a program that the server is writing into a device. }
  LongestWrite = 1920;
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
  { What is installed cannot even be started: an earlier setup was cut off, or antivirus has taken
    the program away }
  IsBroken: Boolean;
  { Stopped by this setup, and not started again yet }
  ServerStopped: Boolean;
  { It did not stop in time, because it is writing a program into a device }
  ServerWriting: Boolean;
  { Windows starts the copies, and no new server has been tried yet }
  Replacing: Boolean;
  ServerWrong, WentBack, DeleteData: Boolean;

function GetCurrentProcessId: DWORD;
  external 'GetCurrentProcessId@kernel32.dll stdcall setuponly';
function FlushFileBuffers(Handle: THandle): BOOL;
  external 'FlushFileBuffers@kernel32.dll stdcall setuponly';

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

{ Runs a program of OTCenter. It says everything twice, first in Turkish, one line each. The
  code is negative when Windows cannot run the program, or when that has crashed. }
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

{ The first line that a program answers with, or nothing when it fails. }
function FirstLine(const Path, Params: String): String;
var
  Output: TExecOutput;
  Code: Integer;
begin
  Result := '';
  try
    if ExecAndCaptureOutput(Path, Params, '', SW_SHOWNORMAL, ewWaitUntilTerminated, Code, Output) then
      if (Code = 0) and (GetArrayLength(Output.StdOut) > 0) then
        Result := Output.StdOut[0];
  except
    Log(GetExceptionMessage);
  end;
  Log(Format('%s %s: "%s"', [Path, Params, Result]));
end;

{ The same for a program of OTCenter }
function Answer(const Name, Params: String): String;
begin
  Result := FirstLine(ExpandConstant('{app}\') + Name, Params);
end;

{ From what a program answers to --version, such as otcenter 1.2.3 }
function VersionIn(const Line: String): String;
var
  Version: Int64;
begin
  Result := Copy(Line, Pos(' ', Line) + 1, Length(Line));
  if not StrToVersion(Result, Version) then
    Result := '';
end;

{ The backup folder that is chosen in the data. The helper for cards works with no other one. }
function ChosenBackups: String;
begin
  Result := Answer('otcenter.exe', '--data ' + Quoted(DataDir) + ' service backups');
  if Result = '' then
    Result := Backups;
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

{ While files are replaced, and after a setup that was cut off, the server runs from there. }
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

{ Copies the programs that are there, and returns why that is not possible. }
function KeepEarlier: String;
var
  Code: Integer;
  Words: String;
begin
  Result := '';
  { Without a program that runs there is nothing to lose, and this setup repairs it. }
  IsBroken := not FileExists(ProgramOf(Server));
  { The copy that watches the plant stays; what lies in the usual place has never worked. }
  if RunsEarlier or not FileExists(ExpandConstant('{app}\otcenter.exe')) then
    Exit;
  Code := Ask('otcenter.exe', 'service keep', Words);
  IsBroken := IsBroken or (Code < 0);
  { A command line that makes no sense to it: it does not know this command. }
  if Code = 2 then
    Result := CustomMessage('KeepUnknown')
  else if Code > 0 then
    Result := FmtMessage(CustomMessage('KeepFailed'), [Words]);
end;

{ Somebody may end this setup by force while the server is stopped. The update goes on without
  a guard: it is only needed when that happens. It waits for the end of `Setup`, or begins at
  once when that is empty, and relieves the one before it. }
procedure PostGuard(const Setup: String);
var
  Code: Integer;
begin
  if not FileExists(Earlier('otcenter-card.exe')) then
    Exit;
  { Not with Ask, which would wait for the end of everything that the program starts. }
  if not Exec(Earlier('otcenter-card.exe'), Trim('service guard ' + Setup),
    ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  Log(Format('Guard: %d', [Code]));
end;

{ Lets Windows start the copies from now on, and returns why that is not possible. }
function HoldEarlier: String;
var
  Params, Words: String;
begin
  Result := '';
  { Otherwise a copy that is missing was made just now, and somebody has taken it away. Without
    it there would be no way back, so the command below has to fail. }
  if not FileExists(Earlier('otcenter.exe'))
    and (IsBroken or not FileExists(ExpandConstant('{app}\otcenter.exe'))) then
    Exit;
  Params := 'service hold';
  { Also when they are not open, because somebody could start them in the next seconds. }
  if IsUpdate then
    Params := Params + ' --aside otcenter-desktop.exe --aside otcenter-bridge.exe';
  if (Ask('previous\otcenter.exe', Params, Words) <> 0) and not IsBroken then
    Result := FmtMessage(CustomMessage('HoldFailed'), [Words]);
end;

{ A program must not be registered before it is on the disk: after a power cut Windows would
  start what is not there. }
procedure WriteOut;
var
  Names: TArrayOfString;
  Stream: TFileStream;
  I: Integer;
begin
  Names := FilesIn(ExpandConstant('{app}'));
  for I := 0 to GetArrayLength(Names) - 1 do
    try
      Stream := TFileStream.Create(ExpandConstant('{app}\') + Names[I], fmOpenReadWrite or fmShareDenyNone);
      try
        if not FlushFileBuffers(Stream.Handle) then
          Log('Not written out: ' + Names[I]);
      finally
        Stream.Free;
      end;
    except
      Log(GetExceptionMessage);
    end;
end;

{ What Windows shows in its list of programs, and what the next setup compares itself with. The
  list may already name a version that has never worked, so the copy itself is asked. }
procedure ListEarlier;
var
  Itself: String;
  Version: Int64;
  Major, Minor, Revision, Build: Word;
begin
  Itself := VersionIn(Answer('previous\otcenter.exe', '--version'));
  if Itself <> '' then
    Installed := Itself;
  if not StrToVersion(Installed, Version) or not RegValueExists(HKLM, About, 'DisplayVersion') then
    Exit;
  UnpackVersionComponents(Version, Major, Minor, Revision, Build);
  RegWriteStringValue(HKLM, About, 'DisplayVersion', Installed);
  RegWriteDWordValue(HKLM, About, 'MajorVersion', Major);
  RegWriteDWordValue(HKLM, About, 'MinorVersion', Minor);
  RegWriteDWordValue(HKLM, About, 'VersionMajor', Major);
  RegWriteDWordValue(HKLM, About, 'VersionMinor', Minor);
end;

{ Lets Windows start the programs in their usual place again and brings the copies back there.
  Starts nothing. }
function PutBack: Boolean;
var
  Words: String;
begin
  Result := False;
  if not FileExists(Earlier('otcenter.exe')) then
    Exit;
  Result := Ask('previous\otcenter.exe', 'service put-back', Words) = 0;
  if Result or RunsEarlier then
    ListEarlier;
end;

{ The new server does not work on this computer: `service install` has ended with this code.
  Returns the earlier one, or nothing when the new one stays. }
function GoBack(Code: Integer): String;
begin
  Result := '';
  { It has gone back to the copies, with their database. Or Windows could not run the new
    program at all. In any other case the new one stays: the earlier one could not read the data
    any more, or the new one is only slow. }
  if (RunsEarlier or (Code < 0)) and PutBack then
    Result := 'otcenter.exe'
  else if RunsEarlier then
    Result := 'previous\otcenter.exe';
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

function HasEnded(const Name: String): Boolean;
begin
  Result := not IsRunning(Name) and not IsBusy(Earlier(Name));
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
  I := 0;
  repeat
    Result := HasEnded(Name);
    if Result then
      Exit;
    Sleep(500);
    I := I + 1;
    { A service that is just starting takes no order. }
    if I mod 10 = 0 then begin
      Code := Quiet('sc.exe', 'stop ' + Service);
      if (Service = Server) and (Code = 0) then
        ServerStopped := True;
      { The server gives a sign of life until it has ended. Usually that takes seconds. }
      ServerWriting := (Service = Server) and (Code = ServiceNotReady) and (I >= 60);
      if ServerWriting and (I < LongestWrite) then
        Last := I + 60;
      { It did not run before: Windows has started it only now, after a crash. }
      if (Last < 120) and (Code <> ServiceMissing) and (Code <> ServiceNotRunning) then
        Last := 120;
    end;
  until I >= Last;
end;

{ After a crash Windows starts the server again up to two minutes later, whatever has happened
  meanwhile, and the server starts the helper for cards. Now that the copies are registered
  this cannot happen in the usual place any more, so one that is still there is the last one.
  Returns why its place does not become free. }
function ClearPlace: String;
var
  I: Integer;
begin
  for I := 0 to 119 do begin
    Result := '';
    if IsRunning('otcenter-card.exe') then
      Result := CustomMessage('CardBusy')
    else if IsRunning('otcenter.exe') then
      Result := FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter.exe')]);
    if Result = '' then
      Exit;
    if I mod 10 = 0 then begin
      Quiet('sc.exe', 'stop ' + Cards);
      Quiet('sc.exe', 'stop ' + Server);
    end;
    Sleep(500);
  end;
end;

{ Nobody watches the plant while a message waits for an answer. When this fails, the end of the
  setup tries it once more. }
procedure StartAgain;
begin
  if ServerStopped then
    ServerStopped := Quiet('sc.exe', 'start ' + Server) <> 0;
end;

function FirewallRule(const Path: String): String;
begin
  Result := 'name="OTCenter" dir=in protocol=TCP program="' + Path + '"';
end;

procedure CloseFirewall;
begin
  { 1 when there is no such rule }
  Quiet('netsh.exe', 'advfirewall firewall delete rule ' + FirewallRule(ExpandConstant('{app}\otcenter.exe')));
  Quiet('netsh.exe', 'advfirewall firewall delete rule ' + FirewallRule(Earlier('otcenter.exe')));
end;

function Allow(const Path: String): Integer;
begin
  Result := Quiet('netsh.exe', 'advfirewall firewall add rule ' + FirewallRule(Path) +
    ' action=allow profile=domain,private');
end;

{ The copy as well: after an update that was cut off it is the one that runs. }
procedure OpenFirewall;
var
  Code: Integer;
begin
  Code := Allow(ExpandConstant('{app}\otcenter.exe'));
  if Code = 0 then
    Code := Allow(Earlier('otcenter.exe'));
  if Code <> 0 then
    SuppressibleMsgBox(FmtMessage(CustomMessage('FirewallFailed'), [IntToStr(Code)]), mbError, MB_OK, IDOK);
end;

{ ---- Setup ---- }

function InitializeSetup: Boolean;
var
  There, Here: Int64;
  IsKnown: Boolean;
  Itself: String;
  I: Integer;
begin
  Result := True;
  for I := 1 to ParamCount do
    IsUpdate := IsUpdate or SameText(ParamStr(I), '/UPDATE');
  ReadServices;
  IsKnown := RegQueryStringValue(HKLM, About, 'DisplayVersion', Installed);
  { After an update that was cut off the list names a version that has never worked. }
  if IsKnown and FileExists(ProgramOf(Server)) then begin
    Itself := VersionIn(FirstLine(ProgramOf(Server), '--version'));
    if Itself <> '' then
      Installed := Itself;
  end;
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
  if (CurPageID = wpFinished) and WentBack and not ServerWrong then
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
  else if not StopService(Server, 'otcenter.exe') then begin
    if ServerWriting then
      Result := CustomMessage('ServerWriting')
    else
      Result := FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter.exe')]);
  end
  { Until its end the server can have started the helper for cards once more. }
  else if not StopService(Cards, 'otcenter-card.exe') then
    Result := CustomMessage('CardBusy')
  else if not IsUpdate and IsRunning('otcenter-bridge.exe') then
    Result := FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter-bridge.exe')]);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  IsGuarded: Boolean;
begin
  Result := KeepEarlier;
  IsGuarded := Result = '';
  if IsGuarded then begin
    PostGuard(IntToStr(GetCurrentProcessId));
    Result := EndPrograms;
  end;
  if Result = '' then begin
    Replacing := True;
    Result := HoldEarlier;
    if Result = '' then
      Result := ClearPlace;
  end;
  if Result = '' then
    Exit;
  if Replacing then
    PutBack;
  Replacing := False;
  StartAgain;
  { This page may stay open for days, and the guard would wait for its end. An earlier one, which
    was looking after a server that does not come up, has left. }
  if IsGuarded then
    PostGuard('');
end;

{ Registers and starts the new server, or the earlier one again. }
procedure InstallServer;
var
  Code: Integer;
  Params, Words, Before, Again: String;
begin
  Params := '--data ' + Quoted(DataDir) + ' service install --listen ' + Address;
  Code := Ask('otcenter.exe', Params, Words);
  if Code <> 0 then
    Before := GoBack(Code);
  WentBack := Before <> '';
  if WentBack then
    Code := Ask(Before, Params, Again);
  { After a removal that has left the data here. The next setup keeps what is registered now, so
    it has to be right also when only the port was taken. }
  if ((Code = 0) or (Code = NoStart)) and (ServiceLine(Cards) = '') then
    Backups := ChosenBackups;
  ServerWrong := Code <> 0;
  { The command found the server stopped, so it does not start it again itself. }
  if ServerWrong then
    StartAgain
  else
    ServerStopped := False;
  if WentBack and ServerWrong then
    SuppressibleMsgBox(FmtMessage(CustomMessage('BothFailed'), ['{#AppVersion}', Installed, IntToStr(Code), Again]),
      mbError, MB_OK, IDOK)
  else if WentBack then
    SuppressibleMsgBox(FmtMessage(CustomMessage('WentBack'), ['{#AppVersion}', Installed]) + #13#10#13#10 + Words,
      mbError, MB_OK, IDOK)
  else if ServerWrong then
    SuppressibleMsgBox(FmtMessage(CustomMessage('ServerFailed'), [IntToStr(Code), Words]), mbError, MB_OK, IDOK);
end;

procedure InstallHelper;
var
  Code: Integer;
  Words: String;
begin
  Code := Ask('otcenter-card.exe', 'service install --data ' + Quoted(DataDir) + ' --backups ' + Quoted(Backups), Words);
  if Code <> 0 then
    SuppressibleMsgBox(FmtMessage(CustomMessage('CardFailed'), [IntToStr(Code), Words]), mbError, MB_OK, IDOK);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep <> ssPostInstall then
    Exit;
  { From here on the way back leads over `service install`. }
  Replacing := False;
  WizardForm.StatusLabel.Caption := CustomMessage('Starting');
  WriteOut;
  CloseFirewall;
  if WizardIsTaskSelected('firewall') then
    OpenFirewall;
  InstallServer;
  { A server that still runs from its copy keeps the helper that belongs to it. }
  if not RunsEarlier then
    InstallHelper;
end;

function GetCustomSetupExitCode: Integer;
begin
  Result := 0;
  if ServerWrong then
    Result := NotRunning
  else if WentBack then
    Result := EarlierIsBack;
end;

{ An update that was given up or has failed leaves the server as it was. When the programs cannot
  be put back it runs from its copy. }
procedure DeinitializeSetup;
begin
  if Replacing then
    PutBack;
  StartAgain;
end;

{ ---- Removal ---- }

{ An update at night has no window, and it would go on with services that are gone. }
function InitializeUninstall: Boolean;
var
  I: Integer;
begin
  { A setup that has just finished needs a moment for its end. }
  for I := 1 to 20 do begin
    Result := not CheckForMutexes('Global\OTCenterSetup');
    if Result then begin
      { From now on no setup begins. }
      CreateMutex('Global\OTCenterSetup');
      Exit;
    end;
    Sleep(500);
  end;
  SuppressibleMsgBox(CustomMessage('SetupOpen'), mbError, MB_OK, IDOK);
end;

procedure GiveUp(const Text: String);
begin
  SuppressibleMsgBox(Text, mbError, MB_OK, IDOK);
  Abort;
end;

procedure RemoveService(const Service, Name: String);
var
  Code: Integer;
  Usual, At, Words: String;
  IsHeld: Boolean;
begin
  Usual := ExpandConstant('{app}\') + Name;
  IsHeld := SameText(ProgramOf(Service), Earlier(Name));
  At := Name;
  { After a setup that was cut off, the other one may be half a file. }
  if IsHeld or not FileExists(Usual) then
    At := 'previous\' + Name;
  if FileExists(ExpandConstant('{app}\') + At) then
    Code := Ask(At, 'service remove', Words)
  else if IsHeld or SameText(ProgramOf(Service), Usual) then
    { Antivirus has taken the program away. The service must not stay without it. }
    Code := Quiet('sc.exe', 'delete ' + Service)
  else
    Exit;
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

{ A window or a bridge that is open since before an update. The two services may run from such a
  file as well, but they are only looked at when they are gone. }
procedure CheckEarlier(const AreGone: Boolean);
var
  Names: TArrayOfString;
  I, Wait: Integer;
begin
  Names := FilesIn(ExpandConstant('{app}\previous'));
  { A window that has just been closed needs a moment for its end. }
  Wait := 10;
  for I := 0 to GetArrayLength(Names) - 1 do
    if SameText(ExtractFileExt(Names[I]), '.old') and (AreGone
      or (Pos('otcenter.exe.', Names[I]) <> 1) and (Pos('otcenter-card.exe.', Names[I]) <> 1)) then
      while IsBusy(Earlier(Names[I])) do begin
        if Wait = 0 then
          GiveUp(FmtMessage(CustomMessage('FileBusy'), [Earlier(Names[I])]));
        Wait := Wait - 1;
        Sleep(500);
      end;
end;

{ With the services its work is over as well, which it notices after a few seconds. It may just be
  bringing the earlier programs back, and that takes a little longer. }
procedure WaitForGuard;
var
  Names: TArrayOfString;
  I, Wait: Integer;
begin
  Names := FilesIn(ExpandConstant('{app}\previous'));
  Wait := 60;
  for I := 0 to GetArrayLength(Names) - 1 do
    while ((Pos('otcenter-guard', Names[I]) = 1) or (Names[I] = 'otcenter.exe'))
      and (Wait > 0) and IsBusy(Earlier(Names[I])) do begin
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
    CheckEarlier(False);
    { Before the helper for cards is stopped: while a question is open, the server could start it
      again. }
    AskAboutData;
    if not StopService(Cards, 'otcenter-card.exe') then
      GiveUp(CustomMessage('CardBusy'));
    RemoveService(Cards, 'otcenter-card.exe');
    RemoveService(Server, 'otcenter.exe');
    WaitForGuard;
    { The service is gone; this waits for the end of its program. }
    if not StopService(Server, 'otcenter.exe') then
      GiveUp(FmtMessage(CustomMessage('FileBusy'), [ExpandConstant('{app}\otcenter.exe')]));
    CheckEarlier(True);
    CloseFirewall;
  end else if (CurUninstallStep = usPostUninstall) and DeleteData then begin
    { The place of the window and the like, only of the person who removes OTCenter }
    DelTree(ExpandConstant('{localappdata}\OTCenter'), True, True, True);
    if not DelTree(DataDir, True, True, True) then
      MsgBox(FmtMessage(CustomMessage('DeleteFailed'), [DataDir]), mbError, MB_OK);
  end;
end;
