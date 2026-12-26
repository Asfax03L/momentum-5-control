# Construit la version portable pour Windows :
# openheadset-control-vX.Y.Z-windows-x86_64-portable.zip dans -Sortie.
# Rien à installer : Windows App Runtime (fichiers de Microsoft, pris par
# windows-reactor-setup dans son paquet NuGet) est à côté des programmes, la
# bibliothèque C++ est liée dans les exécutables, et les données vont dans le
# dossier « Donnees » (fichier portable.txt, voir momentum_core::paths).
param(
    [Parameter(Mandatory)][string]$Version,
    [string]$Sortie = '.'
)
$ErrorActionPreference = 'Stop'
$racine = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$cible = Join-Path $racine 'target\portable'
$bin = Join-Path $cible 'release'

$anciens = $env:RUSTFLAGS
Push-Location $racine
try {
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    & cargo build --release --locked --target-dir $cible -p momentum-winui -p momentum-daemon -p momentum-cli --features momentum-winui/portable
    if ($LASTEXITCODE) { throw "Compilation en échec (code $LASTEXITCODE)" }
} finally {
    $env:RUSTFLAGS = $anciens
    Pop-Location
}

$nom = "openheadset-control-v$Version-windows-x86_64-portable"
$dossier = Join-Path $cible $nom
if (Test-Path $dossier) { Remove-Item -Recurse -Force $dossier }
New-Item -ItemType Directory $dossier | Out-Null
foreach ($f in 'momentum-winui.exe', 'momentum-daemon.exe', 'ctl.exe') {
    Copy-Item (Join-Path $bin $f) $dossier
}
# Fichiers du runtime : bibliothèques, ressources et dossiers de langue ; le
# reste du dossier appartient à Cargo.
Get-ChildItem $bin -File | Where-Object { $_.Extension -in '.dll', '.pri' } | Copy-Item -Destination $dossier
Get-ChildItem $bin -Directory |
    Where-Object { $_.Name -eq 'Microsoft.UI.Xaml' -or $_.Name -match '^[a-z]{2,3}-[A-Za-z-]+$' } |
    Copy-Item -Destination $dossier -Recurse
foreach ($f in 'Microsoft.WindowsAppRuntime.dll', 'Microsoft.ui.xaml.dll') {
    if (-not (Test-Path (Join-Path $dossier $f))) { throw "Fichier du runtime manquant : $f" }
}
Copy-Item (Join-Path $racine 'LICENSE-MIT'), (Join-Path $racine 'LICENSE-APACHE') $dossier
@"
Version portable de Momentum 5 Control $Version

FR  Gardez ce fichier : il indique que les réglages vont dans le dossier
    « Donnees », à côté des programmes. Lancez momentum-winui.exe.
    Quittez d'abord une version installée : une seule peut tenir le casque.
    Mise à jour : remplacez les fichiers, gardez le dossier « Donnees ».
    Les fichiers Microsoft.* et leurs voisins (.dll, .pri, dossiers de
    langue) viennent de Windows App SDK 2 et suivent les conditions de
    Microsoft.

EN  Keep this file: it tells the app to store its settings in the "Donnees"
    folder next to the programs. Start momentum-winui.exe.
    Quit an installed version first: only one can hold the headphones.
    To update, replace the files and keep the "Donnees" folder.
    The Microsoft.* files and their neighbours (.dll, .pri, language folders)
    come from Windows App SDK 2 and follow Microsoft's terms.
"@ | Set-Content -LiteralPath (Join-Path $dossier 'portable.txt') -Encoding utf8

New-Item -ItemType Directory -Force $Sortie | Out-Null
$zip = Join-Path (Resolve-Path $Sortie).Path "$nom.zip"
if (Test-Path $zip) { Remove-Item $zip }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($dossier, $zip, 'Optimal', $true)
Get-Item $zip | Select-Object Name, Length
