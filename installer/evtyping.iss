; EV-typing installer script for Inno Setup 6.7 or later.
; Build it with tools\build-installer.ps1, which passes AppVersion and BuildStamp.

#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif
#ifndef BuildStamp
  #define BuildStamp GetDateTimeString('yyyymmddhhnnss', '', '')
#endif
; Each build goes to its own folder: running apps keep the old DLL loaded, so it cannot be overwritten.
#define DllDir AppVersion + "-" + BuildStamp

[Setup]
AppId={{6888E801-FC12-41E0-B50E-0EE5EA13FF25}
AppName=EV-typing
AppVersion={#AppVersion}
AppVerName=EV-typing {#AppVersion}
AppPublisher=EV-typing
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\EVtyping
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=no
RestartApplications=no
UninstallDisplayName=EV-typing
OutputDir=..\dist
OutputBaseFilename=BareVItyping-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupLogging=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "kbvni"; Description: "EV-typing VNI"; GroupDescription: "Add keyboards to Windows (Vietnamese):"
Name: "kbtelex"; Description: "EV-typing Telex"; GroupDescription: "Add keyboards to Windows (Vietnamese):"; Flags: unchecked

[Files]
Source: "..\target\release\ev_tsf.dll"; DestDir: "{app}\{#DllDir}"; Flags: ignoreversion uninsrestartdelete; AfterInstall: RegisterTextService
Source: "keyboard.ps1"; DestDir: "{app}"; Flags: ignoreversion
; Inno Setup cannot rename unins000.exe; this launcher starts it under a readable name.
Source: "..\target\release\uninstall-BareVItyping.exe"; DestDir: "{app}"; Flags: ignoreversion

[Code]
const
  NewDirName = '{#DllDir}';
  DllName = 'ev_tsf.dll';

function SysExe(const Name: String): String;
begin
  Result := ExpandConstant('{sys}\') + Name;
end;

function RunHidden(const FileName, Params: String): Integer;
var
  Code: Integer;
begin
  if not Exec(FileName, Params, '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  Log(Format('%s %s -> %d', [FileName, Params, Code]));
  Result := Code;
end;

function RunPowerShell(const Params: String; AsOriginalUser: Boolean): Integer;
var
  Exe, Args: String;
  Code: Integer;
  Ok: Boolean;
begin
  Exe := SysExe('WindowsPowerShell\v1.0\powershell.exe');
  Args := '-NoProfile -NonInteractive -ExecutionPolicy Bypass ' + Params;
  if AsOriginalUser then
    Ok := ExecAsOriginalUser(Exe, Args, '', SW_HIDE, ewWaitUntilTerminated, Code)
  else
    Ok := Exec(Exe, Args, '', SW_HIDE, ewWaitUntilTerminated, Code);
  if not Ok then
    Code := -1;
  Log(Format('powershell %s -> %d', [Args, Code]));
  Result := Code;
end;

{ Names of the version folders under Base, except Keep. }
function VersionDirs(const Base, Keep: String): TStringList;
var
  Rec: TFindRec;
begin
  Result := TStringList.Create;
  if FindFirst(Base + '\*', Rec) then
  try
    repeat
      if ((Rec.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0) and (Rec.Name <> '.') and
         (Rec.Name <> '..') and (CompareText(Rec.Name, Keep) <> 0) then
        Result.Add(Rec.Name);
    until not FindNext(Rec);
  finally
    FindClose(Rec);
  end;
  Result.Sort;
end;

function RegisterDll(const Dll: String): Boolean;
begin
  Result := FileExists(Dll) and (RunHidden(SysExe('regsvr32.exe'), '/s "' + Dll + '"') = 0);
end;

procedure UnregisterDll(const Dll: String);
begin
  if FileExists(Dll) then
    RunHidden(SysExe('regsvr32.exe'), '/s /u "' + Dll + '"');
end;

{ Deletes a folder now, or at the next restart when a running app still holds its DLL. }
procedure DeleteDirNowOrLater(const Dir: String);
var
  Rec: TFindRec;
begin
  if DelTree(Dir, True, True, True) or not DirExists(Dir) then
    Exit;
  if FindFirst(Dir + '\*', Rec) then
  try
    repeat
      if (Rec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0 then
        RestartReplace(Dir + '\' + Rec.Name, '');
    until not FindNext(Rec);
  finally
    FindClose(Rec);
  end;
  RestartReplace(Dir, '');
  Log('Scheduled for deletion at restart: ' + Dir);
end;

{ Runs right after the new DLL is copied: swap the COM/TSF registration from the old builds
  to the new one. All builds share one CLSID, so the old ones are unregistered first. }
procedure RegisterTextService;
var
  Base: String;
  Old: TStringList;
  I: Integer;
begin
  Base := ExpandConstant('{app}');
  Old := VersionDirs(Base, NewDirName);
  try
    for I := 0 to Old.Count - 1 do
      UnregisterDll(Base + '\' + Old[I] + '\' + DllName);
    if not RegisterDll(Base + '\' + NewDirName + '\' + DllName) then
    begin
      for I := Old.Count - 1 downto 0 do
        if RegisterDll(Base + '\' + Old[I] + '\' + DllName) then
          Break;
      RaiseException('Could not register the EV-typing text service (regsvr32 failed).');
    end;
  finally
    Old.Free;
  end;
end;

procedure GrantFolderAccess;
var
  Base, Cfg, Icacls: String;
begin
  Icacls := SysExe('icacls.exe');
  Base := ExpandConstant('{app}');
  { Store/UWP apps (ALL APPLICATION PACKAGES) must be able to load the DLL. }
  RunHidden(Icacls, '"' + Base + '" /grant *S-1-15-2-1:(OI)(CI)(RX) /T /Q');
  { Shared settings folder: every app, including sandboxed low-integrity ones, reads and writes it. }
  Cfg := ExpandConstant('{commonappdata}\EVtyping');
  ForceDirectories(Cfg);
  RunHidden(Icacls, '"' + Cfg + '" /grant *S-1-5-32-545:(OI)(CI)M *S-1-15-2-1:(OI)(CI)M /Q');
  RunHidden(Icacls, '"' + Cfg + '" /setintegritylevel (OI)(CI)low /Q');
end;

procedure DeleteOldBuilds;
var
  Base: String;
  Old: TStringList;
  I: Integer;
begin
  Base := ExpandConstant('{app}');
  Old := VersionDirs(Base, NewDirName);
  try
    for I := 0 to Old.Count - 1 do
      DeleteDirNowOrLater(Base + '\' + Old[I]);
  finally
    Old.Free;
  end;
end;

procedure AddKeyboards;
var
  Methods: String;
begin
  Methods := '';
  if WizardIsTaskSelected('kbvni') then
    Methods := 'Vni';
  if WizardIsTaskSelected('kbtelex') then
  begin
    if Methods <> '' then
      Methods := Methods + ',';
    Methods := Methods + 'Telex';
  end;
  if Methods <> '' then
    if RunPowerShell('-File "' + ExpandConstant('{app}\keyboard.ps1') + '" -Add ' + Methods, True) <> 0 then
      Log('Adding keyboards failed; the user can add them in Settings.');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    GrantFolderAccess;
    DeleteOldBuilds;
    AddKeyboards;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Base, Cfg: String;
  Dirs: TStringList;
  I: Integer;
begin
  Base := ExpandConstant('{app}');
  case CurUninstallStep of
    usUninstall:
      begin
        RunPowerShell('-File "' + Base + '\keyboard.ps1" -Remove', False);
        Dirs := VersionDirs(Base, '');
        try
          for I := 0 to Dirs.Count - 1 do
            UnregisterDll(Base + '\' + Dirs[I] + '\' + DllName);
        finally
          Dirs.Free;
        end;
      end;
    usPostUninstall:
      begin
        Dirs := VersionDirs(Base, '');
        try
          for I := 0 to Dirs.Count - 1 do
            DeleteDirNowOrLater(Base + '\' + Dirs[I]);
        finally
          Dirs.Free;
        end;
        if DirExists(Base) and not RemoveDir(Base) then
          RestartReplace(Base, '');
        Cfg := ExpandConstant('{commonappdata}\EVtyping');
        if DirExists(Cfg) and not UninstallSilent and
           (MsgBox('Delete your EV-typing settings (per-app Vietnamese/English choices and hotkey)?',
                   mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES) then
          DelTree(Cfg, True, True, True);
      end;
  end;
end;
