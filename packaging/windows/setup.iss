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
const
  CustomPromptSwitch = '/HORICRACKDATAPROMPT';

function CmdLineParamExists(const Value: string): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Value) = 0 then
    begin
      Result := True;
      Exit;
    end;
end;

function AppendPrompt(const Value: string): string;
begin
  Result := Value;
  if Pos(CustomPromptSwitch, Uppercase(Value)) = 0 then
  begin
    if Pos('/SILENT', Uppercase(Value)) = 0 then
      Result := Result + ' /SILENT';
    Result := Result + ' ' + CustomPromptSwitch;
  end;
end;

{ The uninstall entry runs the uninstaller with /SILENT and our own switch, so
  the only question is ours (the data), not Inno's confirmation and then ours.
  Windows Settings uses QuietUninstallString, Control Panel uses UninstallString,
  so both are updated. The entry is the one naming this install folder. }
procedure CurStepChanged(CurStep: TSetupStep);
var
  Names: TArrayOfString;
  I: Integer;
  Key, Value, Folder: string;
begin
  if CurStep <> ssPostInstall then
    Exit;
  if not RegGetSubkeyNames(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall', Names) then
    Exit;
  Folder := Lowercase(ExpandConstant('{app}'));
  for I := 0 to GetArrayLength(Names) - 1 do
  begin
    Key := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\' + Names[I];
    if not RegQueryStringValue(HKCU, Key, 'UninstallString', Value) then
      Continue;
    if Pos(Folder, Lowercase(Value)) = 0 then
      Continue;
    RegWriteStringValue(HKCU, Key, 'UninstallString', AppendPrompt(Value));
    if RegQueryStringValue(HKCU, Key, 'QuietUninstallString', Value) then
      RegWriteStringValue(HKCU, Key, 'QuietUninstallString', AppendPrompt(Value));
    Exit;
  end;
end;

{ The newest installed uninstaller, for relaunching ourselves when started
  without our switch (double-clicked, or an older registry entry). }
function CurrentUninstaller(): string;
var
  FindRec: TFindRec;
  Name, Best: string;
  Num, BestNum: Integer;
begin
  Best := '';
  BestNum := -1;
  if FindFirst(ExpandConstant('{app}\unins*.exe'), FindRec) then
  begin
    try
      repeat
        Name := FindRec.Name;
        if (Length(Name) > 9) and (Copy(Name, 1, 5) = 'unins')
          and (Copy(Name, Length(Name) - 3, 4) = '.exe') then
        begin
          Num := StrToIntDef(Copy(Name, 6, Length(Name) - 9), -1);
          if Num > BestNum then
          begin
            BestNum := Num;
            Best := ExpandConstant('{app}\') + Name;
          end;
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
  Result := Best;
end;

var
  DataForm: TSetupForm;
  DataCheck: TNewCheckBox;

{ One form: a check box for the launcher's data, Continue and Cancel. A very
  silent uninstall (a script's) keeps the data and asks nothing. Any interactive
  launch without our switch restarts itself with /SILENT and the switch, so Inno's
  own confirmation never appears alongside ours. }
function InitializeUninstall(): Boolean;
var
  Exe: string;
  Code: Integer;
begin
  Result := True;
  if CmdLineParamExists('/VERYSILENT') or CmdLineParamExists('/SUPPRESSMSGBOXES') then
    Exit;
  if not (UninstallSilent and CmdLineParamExists(CustomPromptSwitch)) then
  begin
    Exe := CurrentUninstaller();
    if (Exe <> '') and Exec(Exe, '/SILENT ' + CustomPromptSwitch, '', SW_SHOW, ewNoWait, Code) then
    begin
      Result := False;
      Exit;
    end;
  end;
  DataForm := CreateCustomForm(ScaleX(460), ScaleY(150), False, True);
  DataForm.Caption := 'HoriCrack';
  DataForm.Position := poScreenCenter;
  with TNewStaticText.Create(DataForm) do
  begin
    Parent := DataForm;
    Left := ScaleX(12);
    Top := ScaleY(12);
    Width := ScaleX(436);
    Height := ScaleY(40);
    AutoSize := False;
    WordWrap := True;
    Caption := 'HoriCrack is being removed. Its instances, worlds, settings, accounts and downloaded games are kept unless you tick this:';
  end;
  DataCheck := TNewCheckBox.Create(DataForm);
  with DataCheck do
  begin
    Parent := DataForm;
    Left := ScaleX(12);
    Top := ScaleY(64);
    Width := ScaleX(436);
    Caption := 'Delete data (%APPDATA%\horizon, horizon-launcher, horizon-launcher-location)';
    Checked := False;
  end;
  with TNewButton.Create(DataForm) do
  begin
    Parent := DataForm;
    Caption := 'Continue';
    ModalResult := mrOk;
    Left := ScaleX(358);
    Top := ScaleY(112);
    Width := ScaleX(90);
  end;
  with TNewButton.Create(DataForm) do
  begin
    Parent := DataForm;
    Caption := 'Cancel';
    ModalResult := mrCancel;
    Left := ScaleX(260);
    Top := ScaleY(112);
    Width := ScaleX(90);
  end;
  if DataForm.ShowModal() <> mrOk then
  begin
    Result := False;
    Exit;
  end;
  if DataCheck.Checked then
  begin
    DelTree(ExpandConstant('{userappdata}\horizon'), True, True, True);
    DelTree(ExpandConstant('{userappdata}\horizon-launcher'), True, True, True);
    DelTree(ExpandConstant('{userappdata}\horizon-launcher-location'), True, True, True);
  end;
end;
