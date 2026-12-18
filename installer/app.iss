#ifndef AppVersion
  #define AppVersion "0.1.3"
#endif

#define MyAppName "Familion"
#define MyAppPublisher "Familion Contributors"
#define MyAppExeName "familion.exe"

[Setup]
; Fixed AppId GUID — never change across releases so upgrades replace cleanly.
AppId={{B8F4E2D1-7C3A-4F9B-9E12-6A5D8C0E4B71}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppVerName={#MyAppName} {#AppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=output
OutputBaseFilename=familion-{#AppVersion}-windows-setup
SetupIconFile=..\crates\app-gpui\assets\icons\app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
WizardStyle=modern dynamic
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
UsePreviousTasks=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\fontawesome\LICENSE.txt"; DestDir: "{app}\licenses"; DestName: "FONTAWESOME-LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{userdesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\{#MyAppExeName}"; Flags: nowait runasoriginaluser skipifnotsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    if not UninstallSilent() then
    begin
      DataDir := ExpandConstant('{userappdata}\familion');
      if DirExists(DataDir) then
      begin
        if MsgBox(
          'Do you also want to delete saved Familion user data and settings in:' + #13#10 + DataDir,
          mbConfirmation,
          MB_YESNO or MB_DEFBUTTON2
        ) = IDYES then
        begin
          DelTree(DataDir, True, True, True);
        end;
      end;
    end;
  end;
end;
