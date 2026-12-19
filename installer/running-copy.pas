// Asks a running SnaprKaps to quit before its exe is replaced or removed. Included by SnaprKaps.iss.
// A dev build (run from cargo's target folder) is another copy with its own settings; it is left alone.

const
  WM_CLOSE = $0010;
  PROCESS_QUERY_LIMITED_INFORMATION = $1000;

function FindWindowEx(Parent, After: HWND; ClassName: String; Title: UINT_PTR): HWND;
  external 'FindWindowExW@user32.dll stdcall';
function IsWindowVisible(Wnd: HWND): Integer;
  external 'IsWindowVisible@user32.dll stdcall';
function GetWindowThreadProcessId(Wnd: HWND; var ProcessId: DWORD): DWORD;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function OpenProcess(Access: DWORD; Inherit: Integer; ProcessId: DWORD): UINT_PTR;
  external 'OpenProcess@kernel32.dll stdcall';
function QueryFullProcessImageName(Process: UINT_PTR; Flags: DWORD; Name: String; var Size: DWORD): Integer;
  external 'QueryFullProcessImageNameW@kernel32.dll stdcall';
function CloseHandle(Handle: UINT_PTR): Integer;
  external 'CloseHandle@kernel32.dll stdcall';

// The exe that owns a window; '' when Windows does not say.
function ExeOfWindow(Wnd: HWND): String;
var
  Id, Size: DWORD;
  Process: UINT_PTR;
begin
  Result := '';
  Id := 0;
  GetWindowThreadProcessId(Wnd, Id);
  Process := OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, Id);
  if Process = 0 then
    Exit;
  Size := 1024;
  Result := StringOfChar(' ', Size);
  if QueryFullProcessImageName(Process, 0, Result, Size) <> 0 then
    SetLength(Result, Size)
  else
    Result := '';
  CloseHandle(Process);
end;

// The same rule as Channel::from_exe_path in crates/snaprkaps-settings/src/channel.rs:
// ...\target\[<triple>\]debug|release\x.exe
function IsDevExe(Exe: String): Boolean;
var
  Dir, Profile: String;
begin
  Dir := RemoveBackslashUnlessRoot(ExtractFilePath(Lowercase(Exe)));
  Profile := ExtractFileName(Dir);
  Dir := RemoveBackslashUnlessRoot(ExtractFilePath(Dir));
  Result := ((Profile = 'debug') or (Profile = 'release')) and
    ((ExtractFileName(Dir) = 'target') or
     (ExtractFileName(RemoveBackslashUnlessRoot(ExtractFilePath(Dir))) = 'target'));
end;

var
  // Only the copy in this folder counts; '' for every copy.
  OnlyIn: String;

function Counts(Exe: String): Boolean;
begin
  Result := not IsDevExe(Exe) and ((OnlyIn = '') or (Pos(Lowercase(OnlyIn), Lowercase(Exe)) = 1));
end;

// The next top-level window of this class that belongs to a copy that counts, or 0.
function NextWindow(After: HWND; ClassName: String): HWND;
begin
  Result := FindWindowEx(0, After, ClassName, 0);
  while (Result <> 0) and not Counts(ExeOfWindow(Result)) do
    Result := FindWindowEx(0, Result, ClassName, 0);
end;

function HasVisibleWindow(ClassName: String): Boolean;
var
  Wnd: HWND;
begin
  Wnd := NextWindow(0, ClassName);
  while (Wnd <> 0) and (IsWindowVisible(Wnd) = 0) do
    Wnd := NextWindow(Wnd, ClassName);
  Result := Wnd <> 0;
end;

// False when the person (or a silent run) does not close an open editor, settings or recording.
function CloseRunningCopies(Folder: String; var Closed: Boolean): Boolean;
var
  Wnd: HWND;
  Tries: Integer;
begin
  OnlyIn := Folder;
  Closed := False;
  Result := True;
  while HasVisibleWindow('{#WindowClass}') or HasVisibleWindow('{#RecordClass}') do
    if SuppressibleMsgBox(CustomMessage('WindowOpen'), mbError, MB_RETRYCANCEL, IDCANCEL) <> IDRETRY then
    begin
      Result := False;
      Exit;
    end;

  Wnd := NextWindow(0, '{#MainClass}');
  while Wnd <> 0 do
  begin
    Closed := True;
    PostMessage(Wnd, WM_CLOSE, 0, 0);
    Wnd := NextWindow(Wnd, '{#MainClass}');
  end;
  // Up to ten seconds: the tray icon and the Direct3D device go away first.
  Tries := 0;
  while Closed and (NextWindow(0, '{#MainClass}') <> 0) and (Tries < 100) do
  begin
    Sleep(100);
    Tries := Tries + 1;
  end;
  // The window goes first, the process (and its lock on the exe) a moment later.
  if Closed then
    Sleep(1500);
end;
