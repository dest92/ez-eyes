#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId={{7B2E9A3D-4F18-4C6B-9E51-8A3D2F6C0E41}
AppName=ezeyes
AppVersion={#AppVersion}
AppVerName=ezeyes {#AppVersion}
AppPublisher=ezeyes
DefaultDirName={localappdata}\Programs\ezeyes
DefaultGroupName=ezeyes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
LicenseFile=..\..\LICENSE
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\ezeyes.exe
OutputDir=..\..\target\installer
OutputBaseFilename=ezeyes-setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
english.AutostartTask=Start with Windows (minimized to tray)
spanish.AutostartTask=Iniciar con Windows (minimizado en la bandeja)

[Tasks]
Name: "autostart"; Description: "{cm:AutostartTask}"; Flags: unchecked

[Files]
Source: "..\..\target\release\ezeyes.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\ezeyes"; Filename: "{app}\ezeyes.exe"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "ezeyes"; ValueData: """{app}\ezeyes.exe"" --minimized"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\ezeyes.exe"; Description: "{cm:LaunchProgram,ezeyes}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "taskkill.exe"; Parameters: "/F /IM ezeyes.exe"; Flags: runhidden waituntilterminated; RunOnceId: "KillEzeyes"
Filename: "{app}\ezeyes.exe"; Parameters: "--reset"; Flags: runhidden waituntilterminated; RunOnceId: "ResetGamma"

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  // Close any running tray instance before overwriting the binary during upgrade.
  Exec('taskkill.exe', '/F /IM ezeyes.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'ezeyes');
  end;
end;
