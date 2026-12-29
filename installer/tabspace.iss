; Installer of TabSpace, for one user, without administrator rights. See installer/README.md.
; Built by scripts/build-installer.ps1, which gives Version, Stage (the files to install), Here (this folder) and AppLanguages.

#if Ver != EncodeVer(6, 7, 3)
  #error This script is checked with Inno Setup 6.7.3 only. See installer/README.md before changing the version.
#endif
#ifndef Stage
  #error Use scripts/build-installer.ps1.
#endif

#define Web "https://github.com/V1rg1lee/TabSpace"

[Setup]
; Never changes: Windows recognizes the installed version by it.
AppId={{8E0C6A52-6B1D-4D0B-9C57-1F6B2C7D9A34}
AppName=TabSpace
AppVersion={#Version}
AppVerName=TabSpace {#Version}
AppPublisher=TabSpace
AppPublisherURL={#Web}
AppSupportURL={#Web}/issues
AppUpdatesURL={#Web}/releases
VersionInfoVersion={#Copy(Version, 1, Pos("-", Version + "-") - 1)}
OutputBaseFilename=TabSpace-{#Version}-win-x64-setup

PrivilegesRequired=lowest
DefaultDirName={autopf}\TabSpace
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
; Windows 11.
MinVersion=10.0.22000

; TabSpace is asked to quit by the script below, which checks its answer. Nothing is ever closed by force.
CloseApplications=no
RestartApplications=no
RestartIfNeededByRun=no
; A few files, in a second: stopped halfway, an update would leave two versions mixed.
AllowCancelDuringInstall=no
; What was chosen once is in the settings of TabSpace, and is never asked nor applied again.
UsePreviousTasks=no

WizardStyle=modern dynamic
DisableWelcomePage=no
SetupIconFile=..\assets\tabspace.ico
WizardImageFile=images\welcome-*.png
WizardSmallImageFile=images\logo-*.png
UninstallDisplayIcon={app}\tabspace.exe
UninstallDisplayName=TabSpace
Compression=lzma2
SolidCompression=yes

; A language is offered once its file is in the folder "languages". Inno Setup calls pt-BR "pt_BR": it takes no hyphen.
#define Lang(str Code, str Isl) FileExists(Here + "languages\" + Code + ".isl") ? 'Name: "' + StringChange(Code, "-", "_") + '"; MessagesFile: "' + Isl + ',languages\' + Code + '.isl"' : ''
[Languages]
{#Lang("en", "compiler:Default.isl")}
{#Lang("fr", "compiler:Languages\French.isl")}
{#Lang("zh-CN", "languages\ChineseSimplified.isl")}
{#Lang("ja", "compiler:Languages\Japanese.isl")}
{#Lang("de", "compiler:Languages\German.isl")}
{#Lang("es", "compiler:Languages\Spanish.isl")}
{#Lang("pt-BR", "compiler:Languages\BrazilianPortuguese.isl")}
{#Lang("ko", "compiler:Languages\Korean.isl")}
{#Lang("nl", "compiler:Languages\Dutch.isl")}
{#Lang("zh-TW", "inno\ChineseTraditional.isl")}
{#Lang("ru", "compiler:Languages\Russian.isl")}
{#Lang("pl", "compiler:Languages\Polish.isl")}
{#Lang("tr", "compiler:Languages\Turkish.isl")}
{#Lang("it", "compiler:Languages\Italian.isl")}
{#Lang("vi", "inno\Vietnamese.isl")}
{#Lang("id", "inno\Indonesian.isl")}
{#Lang("uk", "compiler:Languages\Ukrainian.isl,inno\Ukrainian.isl")}
{#Lang("th", "compiler:Languages\Thai.isl")}
{#Lang("hi", "inno\Hindi.isl")}
{#Lang("cs", "compiler:Languages\Czech.isl")}

[Tasks]
Name: "startmenu"; Description: "{cm:TaskStartMenu}"; GroupDescription: "{cm:GroupShortcuts}"; Check: FirstTime
Name: "desktop"; Description: "{cm:TaskDesktop}"; GroupDescription: "{cm:GroupShortcuts}"; Flags: unchecked; Check: FirstTime
Name: "startup"; Description: "{cm:TaskStartup}"; GroupDescription: "{cm:GroupWindows}"; Flags: unchecked; Check: FirstTime
Name: "alttab"; Description: "{cm:TaskAltTab}"; GroupDescription: "{cm:GroupWindows}"; Flags: unchecked; Check: NoSettings
Name: "taskbar"; Description: "{cm:TaskTaskbar}"; GroupDescription: "{cm:GroupWindows}"; Flags: unchecked; Check: NoSettings
Name: "screenspaces"; Description: "{cm:TaskScreenSpaces}"; GroupDescription: "{cm:GroupExperimental}"; Flags: unchecked; Check: NoSettings

[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\TabSpace\TabSpace"; Filename: "{app}\tabspace.exe"; Tasks: startmenu
Name: "{autoprograms}\TabSpace\{cm:ShortcutRecovery}"; Filename: "{app}\restore-windows.cmd"; IconFilename: "{app}\tabspace.exe"; Tasks: startmenu
Name: "{autodesktop}\TabSpace"; Filename: "{app}\tabspace.exe"; Tasks: desktop

[Run]
Filename: "{app}\tabspace.exe"; Description: "{cm:Launch}"; Flags: postinstall nowait skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{8E0C6A52-6B1D-4D0B-9C57-1F6B2C7D9A34}_is1';
  { Names of src/app/mod.rs and src/main.rs. tests/installer.rs checks them. }
  ControlClass = 'TabSpaceControl';
  OnlyInstance = 'Local\TabSpaceUnique';
  QueryLimited = $1000;

var
  PresetPage, LanguagePage: TInputOptionWizardPage;
  AppliedPreset: Integer;
  AppLanguages: TArrayOfString; { code, name, code, name... }
  RemoveSettings: Boolean;

function GetWindowThreadProcessId(Wnd: HWND; var Pid: DWORD): DWORD; external 'GetWindowThreadProcessId@user32.dll stdcall';
function OpenProcess(Access: DWORD; Inherit: BOOL; Pid: DWORD): THandle; external 'OpenProcess@kernel32.dll stdcall';
function CloseHandle(H: THandle): BOOL; external 'CloseHandle@kernel32.dll stdcall';
function QueryFullProcessImageName(H: THandle; Flags: DWORD; Name: String; var Size: DWORD): BOOL; external 'QueryFullProcessImageNameW@kernel32.dll stdcall';

{ ---- What is there already ---- }

{ Folder of the installed version, or nothing. An entry whose program is gone does not count. }
function InstalledIn: String;
begin
  if not RegQueryStringValue(HKCU, UninstallKey, 'Inno Setup: App Path', Result) or not FileExists(AddBackslash(Result) + 'tabspace.exe') then
    Result := '';
end;

function FirstTime: Boolean;
begin
  Result := InstalledIn = '';
end;

{ Settings that are there, kept by an uninstallation for example, are never replaced. }
function NoSettings: Boolean;
begin
  Result := FirstTime and not FileExists(AddBackslash(WizardDirValue) + 'state\settings.txt');
end;

{ The program of the TabSpace that is running, wherever it is, or nothing. }
function RunningProgram: String;
var
  Wnd: HWND;
  Pid, Size: DWORD;
  H: THandle;
begin
  Result := '';
  Wnd := FindWindowByClassName(ControlClass);
  if Wnd = 0 then
    exit;
  GetWindowThreadProcessId(Wnd, Pid);
  H := OpenProcess(QueryLimited, False, Pid);
  if H = 0 then
    exit;
  Size := 1024;
  SetLength(Result, Size);
  if QueryFullProcessImageName(H, 0, Result, Size) then
    SetLength(Result, Size)
  else
    Result := '';
  CloseHandle(H);
end;

{ Windows refuses to write in a program that runs: TabSpace, its guardian or its helper. }
function InUse(const Name: String): Boolean;
var
  S: TFileStream;
begin
  Result := False;
  if (Name = '') or not FileExists(Name) then
    exit;
  try
    S := TFileStream.Create(Name, fmOpenReadWrite or fmShareExclusive);
    S.Free;
  except
    Result := True;
  end;
end;

{ ---- Stopping TabSpace, and proving that the windows are back ---- }

function Alive(const First, Second: String): Boolean;
begin
  Result := (FindWindowByClassName(ControlClass) <> 0) or CheckForMutexes(OnlyInstance) or InUse(First) or InUse(Second);
end;

{ The journal of a TabSpace is there as long as a window, or its button in the taskbar, may have to be put back. }
function Recovered(const Folder: String): Boolean;
var
  Journal: String;
  Code, Turn: Integer;
begin
  Journal := AddBackslash(Folder) + 'state\journal.txt';
  if FileExists(Journal) then begin
    Log('A recovery journal is there: ' + Journal);
    if Exec(AddBackslash(Folder) + 'tabspace.exe', 'restore', '', SW_HIDE, ewNoWait, Code) then
      for Turn := 1 to 60 do begin
        Sleep(250);
        if not FileExists(Journal) and not InUse(AddBackslash(Folder) + 'tabspace.exe') then
          break;
      end;
  end;
  Result := not FileExists(Journal);
end;

{ Asks whichever TabSpace runs to put the windows back and to quit, by the same order as its menu. Never ends it by
  force. Gives what is wrong, or nothing: then no TabSpace runs, and no window waits to be put back. }
function Stop(const Folder: String): String;
var
  Mine, Other, Messenger: String;
  Code, Turn: Integer;
begin
  Result := '';
  Mine := AddBackslash(Folder) + 'tabspace.exe';
  Other := RunningProgram;
  if CompareText(Other, Mine) = 0 then
    Other := '';
  if Alive(Mine, Other) then begin
    Log('TabSpace is running and is asked to quit.');
    Messenger := Mine;
    if not FileExists(Messenger) then
      Messenger := Other;
    Exec(Messenger, 'quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
    for Turn := 1 to 60 do begin
      if not Alive(Mine, Other) then
        break;
      Sleep(250);
    end;
    if Alive(Mine, Other) then begin
      Result := CustomMessage('NotStopped');
      exit;
    end;
  end;
  if not Recovered(Folder) then
    Result := FmtMessage(CustomMessage('NotRestored'), [AddBackslash(Folder) + 'restore-windows.cmd'])
  else if (Other <> '') and not Recovered(ExtractFileDir(Other)) then
    Result := FmtMessage(CustomMessage('NotRestored'), [AddBackslash(ExtractFileDir(Other)) + 'tabspace.exe']);
end;

{ ---- Installation ---- }

{ /EXTRACT=folder writes the two programs there and installs nothing: this is how their SHA-256 are checked. }
function InitializeSetup: Boolean;
var
  Folder: String;
begin
  Folder := ExpandConstant('{param:EXTRACT}');
  Result := Folder = '';
  if not Result then begin
    ExtractTemporaryFile('tabspace.exe');
    ExtractTemporaryFile('tabspace-cli.exe');
    if not ForceDirectories(Folder) or not CopyFile(ExpandConstant('{tmp}\tabspace.exe'), AddBackslash(Folder) + 'tabspace.exe', True)
      or not CopyFile(ExpandConstant('{tmp}\tabspace-cli.exe'), AddBackslash(Folder) + 'tabspace-cli.exe', True) then
      Log('Not extracted.');
  end;
end;

procedure InitializeWizard;
var
  I: Integer;
  Mine: String;
begin
  Mine := ActiveLanguage;
  StringChangeEx(Mine, '_', '-', True);
  AppLanguages := StringSplit('{#AppLanguages}', ['|'], stAll);
  PresetPage := CreateInputOptionPage(wpSelectDir, CustomMessage('PresetTitle'), CustomMessage('PresetAbout'), '', True, False);
  PresetPage.Add(CustomMessage('PresetStandard'));
  PresetPage.Add(CustomMessage('PresetEnhanced'));
  PresetPage.SelectedValueIndex := 0;
  AppliedPreset := 0;
  LanguagePage := CreateInputOptionPage(PresetPage.ID, CustomMessage('LanguageTitle'), CustomMessage('LanguageAbout'), '', True, True);
  for I := 0 to GetArrayLength(AppLanguages) div 2 - 1 do begin
    LanguagePage.Add(AppLanguages[2 * I + 1]);
    { English comes first, and is taken when TabSpace does not speak the language of the installer. }
    if (I = 0) or (AppLanguages[2 * I] = Mine) then
      LanguagePage.SelectedValueIndex := I;
  end;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := ((PageID = PresetPage.ID) and not NoSettings)
    or ((PageID = LanguagePage.ID) and (not NoSettings or (GetArrayLength(AppLanguages) <= 2)));
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  { Only when the choice changed: what was ticked by hand is kept when going back and forth. }
  if (CurPageID = wpSelectTasks) and NoSettings and (AppliedPreset <> PresetPage.SelectedValueIndex) then begin
    AppliedPreset := PresetPage.SelectedValueIndex;
    if AppliedPreset = 1 then
      WizardSelectTasks('alttab,taskbar')
    else
      WizardSelectTasks('!alttab,!taskbar');
  end;
end;

function Below(const Folder, Parent: String): Boolean;
begin
  Result := (Parent <> '') and (Pos(AddBackslash(Lowercase(Parent)), AddBackslash(Lowercase(Folder))) = 1);
end;

{ What prevents an installation in this folder, or nothing. }
function WrongFolder(const Folder: String): String;
begin
  Result := '';
  if not FirstTime then begin
    if CompareText(RemoveBackslashUnlessRoot(Folder), RemoveBackslashUnlessRoot(InstalledIn)) <> 0 then
      Result := FmtMessage(CustomMessage('FolderOther'), [InstalledIn]);
  end else if FileExists(AddBackslash(Folder) + 'tabspace.exe') then
    Result := CustomMessage('FolderPortable')
  else if Below(Folder, ExpandConstant('{commonpf64}')) or Below(Folder, ExpandConstant('{commonpf32}')) or Below(Folder, ExpandConstant('{win}')) then
    Result := CustomMessage('FolderProtected');
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Wrong: String;
begin
  Result := True;
  if CurPageID = wpSelectDir then begin
    Wrong := WrongFolder(WizardDirValue);
    Result := Wrong = '';
    if not Result then
      SuppressibleMsgBox(Wrong, mbError, MB_OK, IDOK);
  end;
end;

function StartupProgram: String;
begin
  if not RegQueryStringValue(HKCU, RunKey, 'TabSpace', Result) then
    Result := '';
end;

function Part(const Title, Text, NewLine, Space: String): String;
begin
  Result := Text;
  StringChangeEx(Result, #13#10, NewLine + Space, True);
  Result := NewLine + NewLine + Title + NewLine + Space + Result;
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo, MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
var
  Running, Mine: String;
begin
  Result := MemoDirInfo;
  if MemoTasksInfo <> '' then
    Result := Result + NewLine + NewLine + MemoTasksInfo;
  if not ShouldSkipPage(LanguagePage.ID) then
    Result := Result + Part(CustomMessage('MemoLanguage'), AppLanguages[2 * LanguagePage.SelectedValueIndex + 1], NewLine, Space);
  Mine := AddBackslash(WizardDirValue) + 'tabspace.exe';
  Running := RunningProgram;
  if CompareText(Running, Mine) = 0 then
    Result := Result + Part(CustomMessage('MemoRunning'), CustomMessage('MemoRunningText'), NewLine, Space)
  else if Running <> '' then
    Result := Result + Part(CustomMessage('MemoOther'), FmtMessage(CustomMessage('MemoOtherText'), [Running]), NewLine, Space);
  if WizardIsTaskSelected('startup') and (StartupProgram <> '') and (CompareText(StartupProgram, '"' + Mine + '"') <> 0) then
    Result := Result + Part(CustomMessage('MemoStartup'), FmtMessage(CustomMessage('MemoStartupText'), [StartupProgram]), NewLine, Space);
end;

{ The last moment before a file changes. A text here stops the installation, and is shown. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := WrongFolder(WizardDirValue);
  if Result = '' then
    Result := Stop(WizardDirValue);
  if Result <> '' then
    Log('Not installed: ' + Result);
end;

{ The first settings, in the file of TabSpace itself. It holds only what differs: TabSpace gives the rest its usual value,
  ignores a line it does not know, and writes the whole file at the first change. }
procedure WriteSettings;
var
  Lines: String;
begin
  if LanguagePage.SelectedValueIndex > 0 then
    Lines := Lines + 'language = ' + AppLanguages[2 * LanguagePage.SelectedValueIndex] + #13#10;
  if WizardIsTaskSelected('alttab') then
    Lines := Lines + 'alt-tab = yes' + #13#10;
  if WizardIsTaskSelected('taskbar') then
    Lines := Lines + 'taskbar-groups = yes' + #13#10;
  if WizardIsTaskSelected('screenspaces') then
    Lines := Lines + 'screen-spaces = yes' + #13#10;
  if Lines = '' then
    exit;
  if not ForceDirectories(ExpandConstant('{app}\state')) or not SaveStringToFile(ExpandConstant('{app}\state\settings.txt'), Lines, False) then
    Log('The first settings could not be written.');
end;

var
  WasFirstTime, HadNoSettings: Boolean;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then begin
    WasFirstTime := FirstTime;
    HadNoSettings := NoSettings;
  end else if CurStep = ssPostInstall then begin
    if HadNoSettings then
      WriteSettings;
    { The very value that TabSpace writes itself, so that its menu shows it and turns it off. }
    if WasFirstTime and WizardIsTaskSelected('startup') then
      RegWriteStringValue(HKCU, RunKey, 'TabSpace', '"' + ExpandConstant('{app}\tabspace.exe') + '"');
  end;
end;

{ ---- Uninstallation ---- }

{ Only what TabSpace writes: a file put there by someone stays, with its folder. }
procedure DeleteSettings(const State: String);
begin
  DelTree(State + '\*.txt', False, True, False);
  DelTree(State + '\*.tmp', False, True, False);
  DelTree(State + '\*.unreadable', False, True, False);
  DeleteFile(State + '\diagnostic.log');
  DelTree(State + '\profiles\*.txt', False, True, False);
  DelTree(State + '\profiles\*.tmp', False, True, False);
  RemoveDir(State + '\profiles');
  DelTree(State + '\icons\*.png', False, True, False);
  DelTree(State + '\icons\*.ico', False, True, False);
  DelTree(State + '\icons\*.tmp', False, True, False);
  RemoveDir(State + '\icons');
  RemoveDir(State);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Wrong, State: String;
begin
  State := ExpandConstant('{app}\state');
  if CurUninstallStep = usAppMutexCheck then begin
    { Nothing is removed before every window is back: the guardian, the journal and the recovery file are still there. }
    Wrong := Stop(ExpandConstant('{app}'));
    while Wrong <> '' do begin
      Log('Not uninstalled: ' + Wrong);
      if SuppressibleMsgBox(Wrong, mbError, MB_RETRYCANCEL, IDCANCEL) <> IDRETRY then
        Abort;
      Wrong := Stop(ExpandConstant('{app}'));
    end;
    RemoveSettings := ExpandConstant('{param:REMOVESETTINGS|no}') = 'yes';
    if DirExists(State) and not RemoveSettings then
      RemoveSettings := SuppressibleMsgBox(FmtMessage(CustomMessage('UninstallSettings'), [State]), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES;
  end else if CurUninstallStep = usUninstall then begin
    if CompareText(StartupProgram, '"' + ExpandConstant('{app}\tabspace.exe') + '"') = 0 then
      RegDeleteValue(HKCU, RunKey, 'TabSpace');
  end else if CurUninstallStep = usPostUninstall then begin
    if RemoveSettings then
      DeleteSettings(State);
    RemoveDir(ExpandConstant('{app}'));
  end;
end;
