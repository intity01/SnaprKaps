; The SnaprKaps installer (Inno Setup 6.7 or later). It installs for the current user only, so it
; needs no administrator rights. Build it with:
;
;   python tools/package.py installer
;
; which passes AppVersion (from Cargo.toml), SourceExe, Notices and OutputDir.

#ifndef AppVersion
  #error Build this with: python tools/package.py installer
#endif
#define Site "https://intity01.github.io/SnaprKaps/"
#define Repo "https://github.com/intity01/SnaprKaps"
; The window classes of the app (crates/snaprkaps-app/src/host.rs, crates/snaprkaps-editor/src/win.rs,
; crates/snaprkaps-app/src/rec/win.rs) and its lock (crates/snaprkaps-settings/src/channel.rs).
; tasks/check_package.py builds a test copy with other names, so it never closes a real SnaprKaps.
#ifndef MainClass
  #define MainClass "SnaprKaps.main"
  #define WindowClass "snaprkaps-editor"
  #define RecordClass "SnaprKaps.rec.bar"
  #define AppLock "Local\SnaprKaps.single-instance"
#endif

[Setup]
; Never change AppId: it is how a new version finds the old one.
AppId={{387501F8-AC4B-4EA0-B676-60BF1BA9511F}
AppName=SnaprKaps
AppVersion={#AppVersion}
AppVerName=SnaprKaps {#AppVersion}
AppPublisher=sakudone.studio
AppPublisherURL={#Site}
AppSupportURL={#Repo}/issues
AppUpdatesURL={#Repo}/releases
AppCopyright=Copyright (c) 2026 sakudone.studio
VersionInfoVersion={#GetVersionNumbersString(SourceExe)}
VersionInfoProductTextVersion={#AppVersion}
VersionInfoProductName=SnaprKaps
VersionInfoDescription=SnaprKaps Setup
PrivilegesRequired=lowest
; The folder tools/install-local.ps1 uses, so Setup takes such a copy over.
DefaultDirName={localappdata}\Programs\SnaprKaps
DisableDirPage=auto
DisableProgramGroupPage=yes
DisableReadyPage=yes
UninstallDisplayName=SnaprKaps
UninstallDisplayIcon={app}\SnaprKaps.exe
SetupIconFile=..\assets\icon\snaprkaps.ico
WizardStyle=modern dynamic
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Windows 11
MinVersion=10.0.22000
; No AppMutex: Setup would check it before its first page. [Code] closes a running copy later, once the
; person has chosen Install or confirmed the removal, so that cancelling leaves it running.
CloseApplications=no
OutputDir={#OutputDir}
OutputBaseFilename=SnaprKaps-Setup
Compression=lzma2/max
SolidCompression=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "th"; MessagesFile: "compiler:Languages\Thai.isl"

[CustomMessages]
en.StartWithWindows=Start SnaprKaps when I sign in to Windows
en.DesktopIcon=Put a shortcut on the desktop
en.Launch=Start SnaprKaps now
en.Comment=Capture, mark up and record the screen
en.WindowOpen=SnaprKaps still has a window open or is recording.%n%nSave your work and close it, then choose Retry.
en.StillRunning=SnaprKaps is still running. Close it from its icon next to the clock, then try again.
th.StartWithWindows=เปิด SnaprKaps เมื่อเข้าสู่ระบบ Windows
th.DesktopIcon=สร้างทางลัดบนเดสก์ท็อป
th.Launch=เปิด SnaprKaps เลย
th.Comment=จับภาพ เขียนบนภาพ และอัดหน้าจอ
th.WindowOpen=SnaprKaps ยังมีหน้าต่างเปิดอยู่ หรือกำลังอัดหน้าจอ%n%nบันทึกงานและปิดหน้าต่างก่อน แล้วกดลองอีกครั้ง
th.StillRunning=SnaprKaps ยังทำงานอยู่ ปิดจากไอคอนข้างนาฬิกาก่อน แล้วลองอีกครั้ง

[Tasks]
; Only for a first install: later the switch in Settings is the person's choice, and stays.
Name: "startup"; Description: "{cm:StartWithWindows}"; Check: IsFirstInstall
Name: "desktopicon"; Description: "{cm:DesktopIcon}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "SnaprKaps.exe"; Flags: ignoreversion
Source: "..\LICENSE-MIT"; DestDir: "{app}"; DestName: "LICENSE-MIT.txt"; Flags: ignoreversion
Source: "..\LICENSE-APACHE"; DestDir: "{app}"; DestName: "LICENSE-APACHE.txt"; Flags: ignoreversion
Source: "{#Notices}"; DestDir: "{app}"; DestName: "THIRD-PARTY-NOTICES.txt"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\SnaprKaps"; Filename: "{app}\SnaprKaps.exe"; Comment: "{cm:Comment}"
Name: "{userdesktop}\SnaprKaps"; Filename: "{app}\SnaprKaps.exe"; Comment: "{cm:Comment}"; Tasks: desktopicon

[Registry]
; The same value the app's own "Start with Windows" switch writes.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "SnaprKaps"; ValueData: """{app}\SnaprKaps.exe"""; Tasks: startup
; Unticked: no copy starts by itself, also not an older one that was started that way.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "SnaprKaps"; Flags: deletevalue; Check: IsFirstInstall; Tasks: not startup

[Run]
Filename: "{app}\SnaprKaps.exe"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent
; A silent update starts again what it closed.
Filename: "{app}\SnaprKaps.exe"; Flags: nowait; Check: ClosedInSilentRun

[Code]
#include "running-copy.pas"

const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{387501F8-AC4B-4EA0-B676-60BF1BA9511F}_is1';

var
  FirstInstall: Boolean;
  ClosedACopy: Boolean;

function IsFirstInstall: Boolean;
begin
  Result := FirstInstall;
end;

function ClosedInSilentRun: Boolean;
begin
  Result := ClosedACopy and WizardSilent;
end;

function InitializeSetup: Boolean;
begin
  FirstInstall := not RegKeyExists(HKCU, UninstallKey) and
    not FileExists(ExpandConstant('{localappdata}\Programs\SnaprKaps\SnaprKaps.exe'));
  Result := True;
end;

// Runs after the person chose Install, before any file is touched. A text stops the installation.
// Every copy is closed, not only the one in this folder: the app allows one at a time.
function PrepareToInstall(var NeedsRestart: Boolean): String;
#ifdef SelfTest
var
  GoOn: Boolean;
#endif
begin
  Result := '';
#ifdef SelfTest
  // Closes the test windows, writes down what it found and stops before installing anything.
  GoOn := CloseRunningCopies(ExpandConstant('{param:OnlyIn}'), ClosedACopy);
  SaveStringToFile(ExpandConstant('{param:ResultFile}'),
    Format('go on=%d closed=%d', [Ord(GoOn), Ord(ClosedACopy)]), False);
  Result := 'Self test';
#else
  if not CloseRunningCopies('', ClosedACopy) or CheckForMutexes('{#AppLock}') then
    Result := CustomMessage('StillRunning');
#endif
end;

// Closes this copy once the person has confirmed, then removes "start with Windows" if it starts this
// copy, whether Setup or the app's own switch wrote it. Settings in %APPDATA%\SnaprKaps and saved
// pictures stay.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Data: String;
begin
  if CurUninstallStep = usAppMutexCheck then
    if not CloseRunningCopies(ExpandConstant('{app}\'), ClosedACopy) then
      Abort;
  if CurUninstallStep <> usUninstall then
    Exit;
  if RegQueryStringValue(HKCU, RunKey, 'SnaprKaps', Data) and
     (Pos(Lowercase(ExpandConstant('{app}\')), Lowercase(Data)) > 0) then
    RegDeleteValue(HKCU, RunKey, 'SnaprKaps');
end;
