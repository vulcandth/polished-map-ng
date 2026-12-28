; Use the verified staging tree. Keep this identity stable across dev updates.
[Setup]
AppId=io.github.vulcandth.polished-map-ng
AppName=Polished Map NG
AppVersion={#Version}-dev-{#Revision}
AppPublisher=Polished Map NG contributors
AppPublisherURL=https://github.com/vulcandth/polished-map-ng
AppSupportURL=https://github.com/vulcandth/polished-map-ng/issues
AppUpdatesURL=https://github.com/vulcandth/polished-map-ng/releases
VersionInfoVersion={#Version}.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
DefaultDirName={userpf}\Polished Map NG
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\polished-map-ng.exe
SetupIconFile=..\..\crates\gui\assets\application\app.ico
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#PackageDir}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{userprograms}\Polished Map NG"; Filename: "{app}\polished-map-ng.exe"
Name: "{userdesktop}\Polished Map NG"; Filename: "{app}\polished-map-ng.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\polished-map-ng.exe"; Description: "{cm:LaunchProgram,Polished Map NG}"; Flags: postinstall nowait skipifsilent unchecked
