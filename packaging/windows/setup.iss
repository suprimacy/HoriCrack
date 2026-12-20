; HoriCrack's Windows installer (Inno Setup 6), built by .github/workflows/launcher.yml:
;   iscc /DAppVersion=1.2.0 /DSource=path\to\horizon-launcher.exe /Odist packaging\windows\setup.iss
; It installs for this user only, without administrator rights, in the same place as install.ps1
; (%LOCALAPPDATA%\Programs\HoriCrack), so either one updates the other's install and the
; launcher's own updates replace the same file. Uninstalling keeps the game, worlds and settings
; (%APPDATA%\horizon-launcher).

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Source
  #define Source "..\..\launcher\target\release\horizon-launcher.exe"
#endif
#define AppName "HoriCrack"
#define AppExe "horicrack.exe"

[Setup]
AppId={{6F0C3B7E-4A1D-4C8B-9E52-3D7A1F2B8C90}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=suprimacy
AppPublisherURL=https://github.com/suprimacy/HoriCrack
AppSupportURL=https://github.com/suprimacy/HoriCrack/issues
AppUpdatesURL=https://github.com/suprimacy/HoriCrack/releases
DefaultDirName={localappdata}\Programs\HoriCrack
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputBaseFilename=HoriCrack-Setup
SetupIconFile=..\icons\horizon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
CloseApplications=force

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Source}"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion

[InstallDelete]
; The launcher's older file name, from installs before the HoriCrack rename.
Type: files; Name: "{app}\horizon-offline-launcher.exe"
Type: files; Name: "{app}\horizon-offline-launcher.exe.lock"

[Icons]
Name: "{userprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Everything the launcher left in its folder, the running-copy lock file included.
Type: filesandordirs; Name: "{app}"

[Code]
{ Asks before removing the launcher's data: instances, worlds, settings, accounts and
  downloaded games. Kept by default, and always kept in a silent uninstall. }
function InitializeUninstall(): Boolean;
var
  Answer: Integer;
begin
  if not UninstallSilent then
  begin
    Answer := MsgBox('Also delete HoriCrack''s data?' + #13#10#13#10 +
      'Instances, worlds, settings, accounts and downloaded games in:' + #13#10 +
      '%APPDATA%\horizon' + #13#10 +
      '%APPDATA%\horizon-launcher' + #13#10 +
      '%APPDATA%\horizon-launcher-location' + #13#10#13#10 +
      'Choose No to keep them.', mbConfirmation, MB_YESNO or MB_DEFBUTTON2);
    if Answer = IDYES then
    begin
      DelTree(ExpandConstant('{userappdata}\horizon'), True, True, True);
      DelTree(ExpandConstant('{userappdata}\horizon-launcher'), True, True, True);
      DelTree(ExpandConstant('{userappdata}\horizon-launcher-location'), True, True, True);
    end;
  end;
  Result := True;
end;
