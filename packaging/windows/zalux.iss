; Inno Setup 6 installer script for Zalux (Windows x64 user-level install — zero UAC required)
; Installed into %LOCALAPPDATA%\Programs\Zalux so the built-in Rust auto-updater can swap binaries
; seamlessly without Administrator elevation prompts.

#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif

[Setup]
AppId={{8E94C33A-6D82-4B79-9F45-3B19D4E8A710}
AppName=Zalix
AppVersion={#MyAppVersion}
AppVerName=Zalix {#MyAppVersion}
AppPublisher=TeeUsagii
AppPublisherURL=https://github.com/TeeUsagii/zalix
AppSupportURL=https://github.com/TeeUsagii/zalix/issues
AppUpdatesURL=https://github.com/TeeUsagii/zalix/releases
DefaultDirName={autopf}\Zalix
DefaultGroupName=Zalix
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\..\dist
OutputBaseFilename=Zalix-Setup-x64
SetupIconFile=..\..\assets\zalux.ico
UninstallDisplayIcon={app}\zalix.exe
UninstallDisplayName=Zalix
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\target\release\zalix.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\zalux.ico"; DestDir: "{app}"; DestName: "zalix.ico"; Flags: ignoreversion
Source: "..\..\assets\zalux.png"; DestDir: "{app}"; DestName: "zalix.png"; Flags: ignoreversion
Source: "..\..\dist\zalix-windows-x64\bin\ffmpeg.exe"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "..\..\dist\zalix-windows-x64\bin\ffprobe.exe"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "..\..\dist\zalix-windows-x64\bin\FFMPEG-LICENSE.txt"; DestDir: "{app}\bin"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\Zalix"; Filename: "{app}\zalix.exe"; IconFilename: "{app}\zalix.ico"; AppUserModelID: "me.zalix.desktop"
Name: "{autodesktop}\Zalix"; Filename: "{app}\zalix.exe"; IconFilename: "{app}\zalix.ico"; AppUserModelID: "me.zalix.desktop"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\me.zalix.desktop"; ValueType: string; ValueName: "DisplayName"; ValueData: "Zalix"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\me.zalix.desktop"; ValueType: string; ValueName: "IconUri"; ValueData: "{app}\zalix.ico"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\me.zalix.desktop"; ValueType: string; ValueName: "IconBackgroundColor"; ValueData: "0"; Flags: uninsdeletekey

[Run]
Filename: "{app}\zalix.exe"; Description: "{cm:LaunchProgram,Zalix}"; Flags: nowait postinstall skipifsilent runasoriginaluser
