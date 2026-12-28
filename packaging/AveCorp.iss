[Setup]
AppId={{3B7A898B-EAD7-4257-AEE4-A21A462EB9CB}
AppName=AveCorp
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}.0
AppUpdatesURL=https://github.com/imkita339-afk/AveCorp/releases/latest
DefaultDirName={localappdata}\Programs\AveCorp
UninstallDisplayIcon={app}\AveCorp.exe
SetupIconFile=..\ui\icon.ico
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DisableDirPage=yes
DisableProgramGroupPage=yes
RestartApplications=no
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputDir=..\dist
#ifdef WithPortraits
OutputBaseFilename=AveCorp-Event-Setup
#else
OutputBaseFilename=AveCorp-Setup
#endif

[Languages]
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Files]
Source: "..\target\MicrosoftEdgeWebview2Setup.exe"; Flags: dontcopy
Source: "..\target\release\AveCorp.exe"; DestDir: "{app}"; Flags: ignoreversion
#ifdef WithPortraits
Source: "..\..\Угадай коллегу\*.jpg"; DestDir: "{app}\portraits"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\..\Угадай коллегу\*.png"; DestDir: "{app}\portraits"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\private\answers.json"; DestDir: "{app}\portraits"; Flags: ignoreversion skipifsourcedoesntexist
#endif

[Icons]
Name: "{userprograms}\AveCorp"; Filename: "{app}\AveCorp.exe"
Name: "{userdesktop}\AveCorp"; Filename: "{app}\AveCorp.exe"

[Run]
Filename: "{app}\AveCorp.exe"; Description: "Запустить AveCorp"; Flags: postinstall nowait skipifsilent
Filename: "{app}\AveCorp.exe"; Flags: nowait; Check: IsAppUpdate

[Code]
function IsAppUpdate: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:AVECORPUPDATE|0}') = '1');
end;

function HasWebView2(Root: Integer): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root,
    'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Result := '';
  if HasWebView2(HKLM32) or HasWebView2(HKCU32) then Exit;
  WizardForm.PreparingLabel.Caption := 'Устанавливаем Microsoft Edge WebView2…';
  ExtractTemporaryFile('MicrosoftEdgeWebview2Setup.exe');
  if not Exec(ExpandConstant('{tmp}\MicrosoftEdgeWebview2Setup.exe'), '/silent /install',
              '', SW_HIDE, ewWaitUntilTerminated, ResultCode)
      or not (HasWebView2(HKLM32) or HasWebView2(HKCU32)) then
    Result := 'Для работы AveCorp нужен Microsoft Edge WebView2. ' +
      'Проверьте подключение к интернету и повторите установку.';
end;
