#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#define AppName "Nyrex Magic DMX"
#define AppExe "NyrexMagicDMX.exe"

[Setup]
AppId={{54483AA4-06F4-4272-9517-9EFA9A33FBC3}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=NyrexFur (MarlonXDev)
AppPublisherURL=https://github.com/MarlonXDev/Nyrex-Magic-DMX
AppSupportURL=https://github.com/MarlonXDev/Nyrex-Magic-DMX/issues
AppUpdatesURL=https://github.com/MarlonXDev/Nyrex-Magic-DMX/releases
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=NyrexMagicDMX-Setup-{#AppVersion}
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
WizardStyle=modern
ShowLanguageDialog=no
LanguageDetectionMethod=none
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes
LicenseFile=license.txt
VersionInfoVersion={#AppVersion}
VersionInfoCompany=NyrexFur
VersionInfoProductName={#AppName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
LicenseLabel3=Please read the following License Agreement. Scroll down to the end of the text to be able to accept it.
LicenseAccepted=I &accept the agreement
LicenseNotAccepted=I &do not accept the agreement

[CustomMessages]
AssocTask=Open .nmdx show files and .nmdxf fixture files with {#AppName}

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "assoc"; Description: "{cm:AssocTask}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\file-icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\.nmdx"; ValueType: string; ValueName: ""; ValueData: "NyrexMagicDMX.Show"; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.nmdx\OpenWithProgids"; ValueType: string; ValueName: "NyrexMagicDMX.Show"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\NyrexMagicDMX.Show"; ValueType: string; ValueName: ""; ValueData: "Nyrex Magic DMX Show"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\NyrexMagicDMX.Show\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\file-icon.ico,0"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\NyrexMagicDMX.Show\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\Applications\{#AppExe}\SupportedTypes"; ValueType: string; ValueName: ".nmdx"; ValueData: ""; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\.nmdxf"; ValueType: string; ValueName: ""; ValueData: "NyrexMagicDMX.Fixture"; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.nmdxf\OpenWithProgids"; ValueType: string; ValueName: "NyrexMagicDMX.Fixture"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\NyrexMagicDMX.Fixture"; ValueType: string; ValueName: ""; ValueData: "Nyrex Magic DMX Fixture"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\NyrexMagicDMX.Fixture\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\file-icon.ico,0"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\NyrexMagicDMX.Fixture\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\Applications\{#AppExe}\SupportedTypes"; ValueType: string; ValueName: ".nmdxf"; ValueData: ""; Flags: uninsdeletekey

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall; Check: ShouldRelaunch

[Code]
type
  TScrollInfo = record
    cbSize: UINT;
    fMask: UINT;
    nMin: Integer;
    nMax: Integer;
    nPage: UINT;
    nPos: Integer;
    nTrackPos: Integer;
  end;

const
  SB_VERT = 1;
  SIF_ALL = 23;

function GetScrollInfo(hWnd: HWND; BarFlag: Integer; var ScrollInfo: TScrollInfo): Integer;
  external 'GetScrollInfo@user32.dll stdcall';
function SetTimer(hWnd: HWND; nIDEvent, uElapse: UINT; lpTimerFunc: LongWord): UINT;
  external 'SetTimer@user32.dll stdcall';
function KillTimer(hWnd: HWND; uIDEvent: UINT): Integer;
  external 'KillTimer@user32.dll stdcall';

var
  LicenseRead: Boolean;
  ScrollTimer: UINT;

function LicenseAtEnd: Boolean;
var
  Info: TScrollInfo;
begin
  Info.cbSize := SizeOf(Info);
  Info.fMask := SIF_ALL;
  if (GetScrollInfo(WizardForm.LicenseMemo.Handle, SB_VERT, Info) <> 0) and (Info.nMax > Integer(Info.nPage)) then
    Result := Info.nPos + Integer(Info.nPage) >= Info.nMax
  else
    Result := True;
end;

procedure UpdateLicenseState;
begin
  WizardForm.LicenseAcceptedRadio.Enabled := LicenseRead;
  if not LicenseRead then
    WizardForm.LicenseAcceptedRadio.Checked := False;
end;

procedure CheckLicenseScroll(Wnd: HWND; Msg: UINT; IDEvent: UINT; Time: DWORD);
begin
  if (not LicenseRead) and LicenseAtEnd then
  begin
    LicenseRead := True;
    UpdateLicenseState;
  end;
end;

function ShouldRelaunch: Boolean;
begin
  Result := ExpandConstant('{param:norelaunch|0}') <> '1';
end;

procedure InitializeWizard;
begin
  LicenseRead := False;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpLicense then
  begin
    UpdateLicenseState;
    if ScrollTimer = 0 then
      ScrollTimer := SetTimer(0, 0, 150, CreateCallback(@CheckLicenseScroll));
  end
  else if ScrollTimer <> 0 then
  begin
    KillTimer(0, ScrollTimer);
    ScrollTimer := 0;
  end;
end;

procedure DeinitializeSetup;
begin
  if ScrollTimer <> 0 then
    KillTimer(0, ScrollTimer);
end;
