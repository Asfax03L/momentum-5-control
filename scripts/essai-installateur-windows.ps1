# Essai de l'installateur Windows (Inno Setup), en silencieux :
#   1. (si -Precedente) version précédente installée par installer.ps1 ;
#   2. installation par l'installateur (mise à jour par-dessus) ;
#   3. réinstallation par-dessus elle-même ;
#   4. désinstallation : programmes, raccourci et démarrage retirés,
#      réglages gardés.
# Arrêt à la première anomalie. Pour la CI et pour un essai sur un PC.
param(
    [Parameter(Mandatory)][string]$Installateur,
    [Parameter(Mandatory)][string]$Version,
    # Dossier d'une archive Windows précédente (avec installer.ps1).
    [string]$Precedente,
    [string]$VersionPrecedente,
    [string]$BinCandidat,
    # Sans Windows App Runtime 2 (CI sans runtime seulement).
    [switch]$SansRuntime,
    # Hôte de CI sans casque. Lance WinUI en mode normal et attend son daemon.
    [switch]$VerifierDemarrage
)
$ErrorActionPreference = 'Stop'
$dest = Join-Path $env:LOCALAPPDATA 'Programs\momentum-ctl-win'
$ctl = Join-Path $dest 'ctl.exe'
$raccourci = Join-Path ([Environment]::GetFolderPath('Programs')) 'Momentum 5 Control.lnk'
$ancienRaccourci = Join-Path ([Environment]::GetFolderPath('Programs')) 'OpenHeadset Control.lnk'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$desinstallation = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{67997F7F-2010-488F-9966-CE13D6A42173}_is1'
$reglages = Join-Path $env:LOCALAPPDATA 'momentum-ctl-win'

function Verifier($condition, $message) {
    if (-not $condition) { throw "Échec : $message" }
    "ok : $message"
}

function Installer {
    $arguments = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/TASKS=demarrage')
    if ($SansRuntime) { $arguments += '/SANSRUNTIME' }
    $p = Start-Process $Installateur -ArgumentList $arguments -Wait -PassThru
    Verifier ($p.ExitCode -eq 0) "installateur terminé (code $($p.ExitCode))"
    $v = & $ctl --version
    Verifier ($v -eq "ctl $Version") "version installée : $v"
    if ($BinCandidat) {
        foreach ($nom in 'ctl.exe','momentum-daemon.exe','momentum-winui.exe') {
            $attendu = (Get-FileHash -LiteralPath (Join-Path $BinCandidat $nom) -Algorithm SHA256).Hash
            Verifier ((Get-FileHash -LiteralPath (Join-Path $dest $nom) -Algorithm SHA256).Hash -eq $attendu) "binaire candidat $nom"
        }
    }
    Verifier ((Get-FileHash -LiteralPath $temoin).Hash -eq $empreinte) 'données témoins intactes'
    Verifier (Test-Path $raccourci) 'raccourci du menu Démarrer'
    Verifier (-not (Test-Path $ancienRaccourci)) 'ancien raccourci retiré'
    Verifier ((Get-ItemProperty $run -ErrorAction SilentlyContinue).'OpenHeadset Control' -like '*momentum-winui.exe" --cache') 'démarrage avec Windows'
    Verifier ((Get-ItemProperty $desinstallation).DisplayVersion -eq $Version) 'inscrit dans Applications installées'
}

function ServiceRepondApresOuverture {
    $log = New-TemporaryFile
    try {
        $p = Start-Process (Join-Path $dest 'momentum-winui.exe') -RedirectStandardError $log.FullName -PassThru
        $limite = (Get-Date).AddSeconds(45)
        do {
            if ($p.HasExited) { break }
            $daemon = Get-Process momentum-daemon -ErrorAction SilentlyContinue |
                Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq $dest }
            if ($daemon) {
                $etat = & $ctl --service-requis --json etat 2>$null
                if ($LASTEXITCODE -eq 0 -and ($etat | ConvertFrom-Json).version -eq 1) {
                    return $true
                }
            }
            Start-Sleep -Seconds 1
        } while ((Get-Date) -lt $limite)
        Get-Content -LiteralPath $log.FullName -Tail 20 | ForEach-Object { Write-Warning $_ }
        return $false
    } finally {
        # Le journal peut rester ouvert jusqu'à l'arrêt par le désinstalleur.
        Remove-Item -LiteralPath $log.FullName -ErrorAction SilentlyContinue
    }
}

if ($VerifierDemarrage -and $SansRuntime) {
    throw 'Le test de démarrage demande le Windows App Runtime.'
}

if ($Precedente) {
    '== version précédente (installer.ps1)'
    $script = Join-Path $Precedente 'installer.ps1'
    $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script)
    if ($SansRuntime) { $arguments += '-SansRuntime' }
    & powershell @arguments
    Verifier ($LASTEXITCODE -eq 0) 'installation de la référence'
    Get-Process momentum-winui, momentum-daemon -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq $dest } |
        Stop-Process -Force
    $ancienne = & $ctl --version
    Verifier ($LASTEXITCODE -eq 0) 'CLI de référence disponible'
    if ($VersionPrecedente) {
        Verifier ($ancienne -eq "ctl $VersionPrecedente") "référence $VersionPrecedente"
        if ($VersionPrecedente -eq $Version) { "Réinstallation de la même version $Version" }
        else { "Migration $VersionPrecedente vers $Version" }
    }
}
New-Item -ItemType Directory -Force $reglages | Out-Null
$temoin = Join-Path $reglages 'essai-installateur.txt'
if (Test-Path -LiteralPath $temoin) { throw 'Témoin existant, utiliser un profil isolé' }
'témoin' | Set-Content -LiteralPath $temoin
$empreinte = (Get-FileHash -LiteralPath $temoin).Hash

'== installation ou mise à jour'
Installer
'== réinstallation par-dessus'
Installer

'== mise à jour après avoir coupé le démarrage depuis l''application'
function MiseAJour([string]$quoi, [string[]]$options) {
    $arguments = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') + $options
    if ($SansRuntime) { $arguments += '/SANSRUNTIME' }
    $p = Start-Process $Installateur -ArgumentList $arguments -Wait -PassThru
    Verifier ($p.ExitCode -eq 0) "$quoi : terminé"
}
function DemarrageActif { $null -ne (Get-ItemProperty $run -ErrorAction SilentlyContinue).'OpenHeadset Control' }
Remove-ItemProperty -Path $run -Name 'OpenHeadset Control'
MiseAJour 'sans option' @()
Verifier (-not (DemarrageActif)) 'démarrage coupé : il le reste'
MiseAJour 'case cochée' @('/TASKS=demarrage')
Verifier (DemarrageActif) 'démarrage demandé : il est remis'
MiseAJour 'sans option' @()
Verifier (DemarrageActif) 'démarrage actif : il le reste'
MiseAJour 'case décochée' @('/TASKS=')
Verifier (-not (DemarrageActif)) 'case décochée : le démarrage est retiré'
if ($BinCandidat) {
    # Même règle avec le script de l'archive.
    $archive = Join-Path ([IO.Path]::GetTempPath()) "archive-$PID"
    New-Item -ItemType Directory $archive | Out-Null
    Copy-Item (Join-Path $BinCandidat 'ctl.exe'), (Join-Path $BinCandidat 'momentum-daemon.exe'), (Join-Path $BinCandidat 'momentum-winui.exe'), (Join-Path $PSScriptRoot 'installer.ps1') $archive
    $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $archive 'installer.ps1'))
    if ($SansRuntime) { $arguments += '-SansRuntime' }
    $sortie = & powershell @arguments
    Verifier ($LASTEXITCODE -eq 0) 'installer.ps1 par-dessus'
    Verifier (($sortie -match 'marrage de Windows') -match 'coup') 'installer.ps1 : il annonce le démarrage coupé'
    Verifier (-not (DemarrageActif)) 'installer.ps1 : le démarrage reste coupé'
    Get-Process momentum-winui, momentum-daemon -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq $dest } | Stop-Process -Force
    Remove-Item -Recurse -Force $archive
}
MiseAJour 'retour' @('/TASKS=demarrage')

if ($VerifierDemarrage) {
    '== mise à jour demandée depuis l''application (mêmes options)'
    Start-Process (Join-Path $dest 'momentum-winui.exe') -ArgumentList '--cache'
    Start-Sleep -Seconds 3
    $avant = Get-Process momentum-winui -ErrorAction SilentlyContinue | Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq $dest }
    Verifier $avant 'application en marche avant la mise à jour'
    $p = Start-Process $Installateur -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/RELANCER', '/TASKS=demarrage' -PassThru
    # Pas de -Wait : il attendrait aussi l'application relancée.
    $null = $p.Handle
    if (-not $p.WaitForExit(120000)) { throw 'Mise à jour sans fin' }
    Verifier ($p.ExitCode -eq 0) "mise à jour terminée (code $($p.ExitCode))"
    $limite = (Get-Date).AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 500
        $apres = Get-Process momentum-winui -ErrorAction SilentlyContinue | Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq $dest }
    } while (-not $apres -and (Get-Date) -lt $limite)
    Verifier ($apres -and $apres.Id -ne $avant.Id) 'application relancée après la mise à jour'
    Get-Process momentum-winui, momentum-daemon -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq $dest } | Stop-Process -Force
}

$serviceRepond = $null
if ($VerifierDemarrage) {
    '== démarrage de WinUI et réponse du daemon'
    try { $serviceRepond = ServiceRepondApresOuverture }
    catch { Write-Warning $_; $serviceRepond = $false }
}

'== désinstallation'
$desinstalleur = Join-Path $dest 'unins000.exe'
$p = Start-Process $desinstalleur -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
Verifier ($p.ExitCode -eq 0) "désinstallation terminée (code $($p.ExitCode))"
# Le désinstalleur se retire après coup.
foreach ($i in 1..20) { if (-not (Test-Path $ctl)) { break }; Start-Sleep -Milliseconds 500 }
Verifier (-not (Test-Path $ctl)) 'programmes retirés'
Verifier (-not (Test-Path $raccourci)) 'raccourci retiré'
Verifier ($null -eq (Get-ItemProperty $run -ErrorAction SilentlyContinue).'OpenHeadset Control') 'démarrage retiré'
Verifier (-not (Test-Path $desinstallation)) 'retiré des Applications installées'
Verifier ((Get-FileHash -LiteralPath $temoin).Hash -eq $empreinte) 'réglages gardés'
Remove-Item $temoin
if ($VerifierDemarrage) {
    Verifier $serviceRepond 'WinUI démarre le daemon et la CLI reçoit un état IPC'
    $actifs = Get-Process momentum-winui, momentum-daemon -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and [IO.Path]::GetDirectoryName($_.Path) -eq $dest }
    Verifier (-not $actifs) 'le désinstalleur a arrêté les processus de cette installation'
}
'Essai de l''installateur réussi.'
