[Setup]
AppName=Motorhead (1998) RU
AppVersion=0.11.0
AppPublisher=DolphinPS2
DefaultDirName={autopf}\Motorhead-1998-RU
DefaultGroupName=Motorhead (1998) RU
OutputDir=../dist/releases
OutputBaseFilename=motorhead-rust-0.11.0-windows-setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages/Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "../dist/win_stage/motorhead.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "../dist/win_stage/motorhead-launcher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "../README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "../LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "../dist/game_files/README.txt"; DestDir: "{app}/game_files"; Flags: ignoreversion

[Icons]
Name: "{group}\Motorhead (1998) RU"; Filename: "{app}/motorhead-launcher.exe"
Name: "{group}\Motorhead (Direct Launch)"; Filename: "{app}/motorhead.exe"
Name: "{autodesktop}\Motorhead (1998) RU"; Filename: "{app}/motorhead-launcher.exe"; Tasks: desktopicon

[Run]
Filename: "{app}/motorhead-launcher.exe"; Description: "{cm:LaunchProgram,Motorhead (1998) RU}"; Flags: nowait postinstall skipifsilent
