; Installateur Windows de Momentum 5 Control (Inno Setup 6), par
; utilisateur, sans droits administrateur. Même dossier, même raccourci et
; même entrée de démarrage que scripts/installer.ps1 : une installation par
; le script est mise à jour par cet installateur, et inversement.
;
; Construction (release.yml) :
;   iscc /DVersion=0.14.0 /DBin=<dossier des .exe> /DRacine=<dépôt> /O<sortie> packaging\windows\openheadset-control.iss
;
; Installation silencieuse (winget, essais) : /VERYSILENT /SUPPRESSMSGBOXES
; /NORESTART. /SANSRUNTIME installe même sans Windows App Runtime 2
; (essais en CI seulement : l'interface ne démarrerait pas).
; Désinstallation : Paramètres > Applications, ou unins000.exe /VERYSILENT.
; Réglages, scènes et journaux restent dans %LOCALAPPDATA%\momentum-ctl-win.

#ifndef Version
  #error Passer /DVersion=X.Y.Z
#endif
#ifndef Bin
  #define Bin "..\..\target\release"
#endif
#ifndef Racine
  #define Racine "..\.."
#endif

[Setup]
AppId={{67997F7F-2010-488F-9966-CE13D6A42173}
AppName=Momentum 5 Control
AppVersion={#Version}
AppVerName=Momentum 5 Control {#Version}
AppPublisher=Asfax03L
AppPublisherURL=https://github.com/Asfax03L/momentum-5-control
AppSupportURL=https://github.com/Asfax03L/momentum-5-control/issues
AppUpdatesURL=https://github.com/Asfax03L/momentum-5-control/releases
AppComments={cm:AppComments}
VersionInfoVersion={#Version}
DefaultDirName={localappdata}\Programs\momentum-ctl-win
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputBaseFilename=openheadset-control-v{#Version}-windows-x86_64-installateur
UninstallDisplayName=Momentum 5 Control
UninstallDisplayIcon={app}\momentum-winui.exe
LicenseFile={#Racine}\LICENSE-MIT
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; Les processus sont arrêtés par [Code] (même règle que installer.ps1).
CloseApplications=no
RestartApplications=no
; La case du démarrage suit l'état réel de Windows ([Code]), pas le choix
; fait lors d'une installation précédente.
UsePreviousTasks=no

[Languages]
; Langue de Windows : français si c'est la sienne, anglais sinon.
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
fr.AppComments=Réglages du casque Sennheiser MOMENTUM 5 (non officiel, sans lien avec Sennheiser ni Sonova)
en.AppComments=Sennheiser MOMENTUM 5 headphone settings (unofficial, not affiliated with Sennheiser or Sonova)
fr.TaskAutostart=Lancer Momentum 5 Control au démarrage de Windows
en.TaskAutostart=Start Momentum 5 Control with Windows
fr.ShortcutComment=Momentum 5 Control : réglages du MOMENTUM 5 (non officiel)
en.ShortcutComment=Momentum 5 Control: MOMENTUM 5 settings (unofficial)
fr.RunApp=Lancer Momentum 5 Control
en.RunApp=Start Momentum 5 Control
fr.RuntimeAbsent=Windows App Runtime 2 x64, version 2.6.4.0 ou plus récente, est nécessaire. Ouvrir la page officielle de Microsoft ? Choisissez l'installateur x64 du canal stable et vérifiez sa signature Microsoft, puis relancez cet installateur.
en.RuntimeAbsent=Windows App Runtime 2 x64, version 2.6.4.0 or newer, is required. Open the official Microsoft download page? Choose the stable x64 installer and verify its Microsoft signature, then run this setup again.
fr.PageRuntimeIndisponible=La page n'a pas pu s'ouvrir. Adresse : https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads
en.PageRuntimeIndisponible=The page could not be opened. Address: https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads
fr.VisualCppAbsent=Le redistribuable Microsoft Visual C++ v14 x64 est nécessaire. Installez le package x64 signé par Microsoft, puis relancez Momentum 5 Control. Page officielle : %1
en.VisualCppAbsent=The Microsoft Visual C++ v14 x64 Redistributable is required. Install the Microsoft-signed x64 package, then run Momentum 5 Control setup again. Official page: %1
fr.ProcessusActif=Impossible d'arrêter Momentum 5 Control dans son dossier d'installation. Quittez-le depuis l'icône de la zone de notification, puis réessayez.
en.ProcessusActif=Could not stop Momentum 5 Control in its installation folder. Quit it from the notification area, then try again.

[Tasks]
; Une seule des deux paraît, avec le même texte : cochée d'office, ou décochée
; si le démarrage a été coupé depuis l'application. Changer la case dans
; [Code] ne marche pas en silencieux : la liste n'y est pas encore remplie.
Name: "demarrage"; Description: "{cm:TaskAutostart}"; Check: not DemarrageCoupe
Name: "demarrage_coupe"; Description: "{cm:TaskAutostart}"; Flags: unchecked; Check: DemarrageCoupe

[Files]
Source: "{#Bin}\momentum-winui.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Bin}\momentum-daemon.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Bin}\ctl.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Racine}\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Racine}\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; Même nom que installer.ps1 : relancer l'exécutable montre la fenêtre de
; l'instance en cours.
Name: "{userprograms}\Momentum 5 Control"; Filename: "{app}\momentum-winui.exe"; WorkingDir: "{app}"; Comment: "{cm:ShortcutComment}"

[InstallDelete]
; Raccourci des versions 1.9.1 et antérieures, sous l'ancien nom du projet.
Type: files; Name: "{userprograms}\OpenHeadset Control.lnk"

[Registry]
; Même entrée que l'interface et installer.ps1 (réglable dans l'interface).
; Le nom de la valeur est une clé interne : le changer créerait un second
; démarrage chez ceux qui mettent à jour.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "OpenHeadset Control"; ValueData: """{app}\momentum-winui.exe"" --cache"; Tasks: demarrage or demarrage_coupe; Flags: uninsdeletevalue
; Case décochée : le démarrage est retiré, s'il existait.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "OpenHeadset Control"; Tasks: not demarrage and not demarrage_coupe; Flags: deletevalue
; L'entrée reste à la désinstallation si l'utilisateur l'a créée depuis
; l'interface sans la tâche : elle est retirée ici dans tous les cas.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "OpenHeadset Control"; Flags: uninsdeletevalue dontcreatekey

[UninstallDelete]
; Dossiers de travail d'installer.ps1 (version précédente gardée).
Type: filesandordirs; Name: "{localappdata}\Programs\momentum-ctl-win.ancien"
Type: filesandordirs; Name: "{localappdata}\Programs\momentum-ctl-win.nouveau"

[Run]
Filename: "{app}\momentum-winui.exe"; Description: "{cm:RunApp}"; Flags: nowait postinstall skipifsilent

[Code]
{ Mise à jour demandée depuis l'application (/RELANCER) : elle est arrêtée
  pour être remplacée, puis relancée ici, même si l'installation a échoué. }
var
  Arretee: Boolean;

function PowerShell(Script: String): Integer;
var
  Code: Integer;
begin
  if not Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -Command "' + Script + '"',
    '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  Result := Code;
end;

{ L'interface WinUI demande le paquet framework Microsoft.WindowsAppRuntime.2 en
  version 2.6.4.0 au moins (windows-reactor : RUNTIME_VERSION 2.6.4).
  Un runtime plus ancien (2.0.x) fait afficher une boîte d'erreur à l'interface,
  qui ne lance alors jamais le service. Nom exact : les paquets
  Microsoft.WindowsAppRuntime.CBS.2 portent leur propre numéro de version. }
function RuntimePresent(): Boolean;
begin
  Result := PowerShell('if (Get-AppxPackage -Name ''Microsoft.WindowsAppRuntime.2'' | ' +
    'Where-Object { $_.Architecture -eq ''X64'' -and [version]$_.Version -ge [version]''2.6.4.0'' }) ' +
    '{ exit 0 } else { exit 1 }') = 0;
end;

function VisualCppPresent(): Boolean;
begin
  Result := PowerShell(
    '$sys = if ([Environment]::Is64BitProcess) { ''System32'' } else { ''Sysnative'' }; ' +
    'if (Test-Path -LiteralPath (Join-Path $env:WINDIR ($sys + ''\vcruntime140.dll'')) ' +
    '-PathType Leaf) { exit 0 } else { exit 1 }') = 0;
end;

{ Processus du projet lancés depuis ce dossier, ancienne icône Slint comprise. }
function StopInstalled(): Boolean;
var
  Dossier: String;
begin
  Dossier := ExpandConstant('{localappdata}\Programs\momentum-ctl-win');
  StringChangeEx(Dossier, '''', '''''', True);
  Result := PowerShell('$ErrorActionPreference = ''Stop''; ' +
    'Get-Process momentum-tray, momentum-winui, momentum-daemon -ErrorAction SilentlyContinue | ' +
    'Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq ''' + Dossier + ''' } | ' +
    'Stop-Process -Force; Start-Sleep -Milliseconds 500') = 0;
end;

function InitializeSetup(): Boolean;
var
  Code: Integer;
  PrerequisiteMessage: String;
begin
  Result := True;
  if (Pos('/SANSRUNTIME', UpperCase(GetCmdTail)) = 0) and not RuntimePresent() then
  begin
    Result := False;
    if not WizardSilent() then
      if SuppressibleMsgBox(ExpandConstant('{cm:RuntimeAbsent}'), mbConfirmation, MB_YESNO, IDNO) = IDYES then
        if not ShellExec('open', 'https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads',
          '', '', SW_SHOWNORMAL, ewNoWait, Code) then
          SuppressibleMsgBox(ExpandConstant('{cm:PageRuntimeIndisponible}'), mbError, MB_OK, IDOK);
    exit;
  end;
  if not VisualCppPresent() then
  begin
    Result := False;
    PrerequisiteMessage := FmtMessage(CustomMessage('VisualCppAbsent'), [
      'https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist']);
    Log(PrerequisiteMessage);
    if not WizardSilent() then
      SuppressibleMsgBox(PrerequisiteMessage, mbError, MB_OK, IDOK);
  end;
end;

{ Mise à jour, démarrage coupé depuis l'application : la case proposée est
  décochée. /TASKS= et /MERGETASKS= décident s'ils sont donnés. }
function DemarrageCoupe(): Boolean;
begin
  Result := (Pos('TASKS=', UpperCase(GetCmdTail)) = 0)
    and FileExists(ExpandConstant('{localappdata}\Programs\momentum-ctl-win\momentum-winui.exe'))
    and not RegValueExists(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'OpenHeadset Control');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  Arretee := StopInstalled();
  if not Arretee then
    Result := ExpandConstant('{cm:ProcessusActif}');
end;

procedure DeinitializeSetup();
var
  Code: Integer;
  Programme: String;
begin
  Programme := ExpandConstant('{localappdata}\Programs\momentum-ctl-win\momentum-winui.exe');
  if Arretee and (Pos('/RELANCER', UpperCase(GetCmdTail)) > 0) and FileExists(Programme) then
    Exec(Programme, '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;

function InitializeUninstall(): Boolean;
begin
  Result := StopInstalled();
  if not Result then
    SuppressibleMsgBox(ExpandConstant('{cm:ProcessusActif}'), mbError, MB_OK, IDOK);
end;
