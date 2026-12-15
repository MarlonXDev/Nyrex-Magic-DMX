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
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes
LicenseFile=..\LICENSE
VersionInfoVersion={#AppVersion}
VersionInfoCompany=NyrexFur
VersionInfoProductName={#AppName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[CustomMessages]
english.AssocTask=Open .nmdx show files with {#AppName}
german.AssocTask=.nmdx-Showdateien mit {#AppName} öffnen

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

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall
