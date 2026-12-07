#ifndef MyAppVersion
#define MyAppVersion "0.0.0"
#endif

[Setup]
AppName=ASCII Eye
AppVersion={#MyAppVersion}
DefaultDirName={autopf}\asciieye
DefaultGroupName=ASCII Eye
OutputDir=Output
OutputBaseFilename=setup-asciieye-x64
Compression=lzma2
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\asciieye.exe

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"

[Files]
Source: "REPO_ROOT\target\release\asciieye.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "REPO_ROOT\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs
Source: "REPO_ROOT\README.md"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "REPO_ROOT\LICENSE"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{group}\ASCII Eye"; Filename: "{app}\asciieye.exe"
Name: "{autodesktop}\ASCII Eye"; Filename: "{app}\asciieye.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\asciieye.exe"; Description: "Launch ASCII Eye"; Flags: nowait postinstall skipifsilent
