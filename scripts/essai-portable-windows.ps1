# Essai de la version portable : décompressée ailleurs, elle doit utiliser
# le Windows App Runtime de son dossier et y garder ses données.
#
# Usage : .\scripts\essai-portable-windows.ps1 -Archive ...-portable.zip
param([Parameter(Mandatory)][string]$Archive)
$ErrorActionPreference = 'Stop'
function Verifier($condition, $message) {
    if (-not $condition) { throw "Échec : $message" }
    "ok : $message"
}
$base = Join-Path ([IO.Path]::GetTempPath()) "essai portable $PID"
Expand-Archive $Archive -DestinationPath $base
$p = $null
try {
    $dossier = (Get-ChildItem $base -Directory | Select-Object -First 1).FullName
    # Commande qui crée les données : elles vont à côté des programmes.
    & (Join-Path $dossier 'ctl.exe') scenes | Out-Null
    Verifier ($LASTEXITCODE -eq 0) 'ctl répond'
    $p = Start-Process (Join-Path $dossier 'momentum-winui.exe') -ArgumentList '--demo' -PassThru
    $limite = (Get-Date).AddSeconds(30)
    do {
        Start-Sleep -Milliseconds 500
        $p.Refresh()
        if ($p.HasExited) { throw "Échec : l'interface s'est arrêtée (code $($p.ExitCode))" }
    } while ($p.MainWindowHandle -eq 0 -and (Get-Date) -lt $limite)
    Verifier ($p.MainWindowHandle -ne 0) 'fenêtre ouverte'
    $modules = $p.Modules | Where-Object { $_.ModuleName -in 'Microsoft.ui.xaml.dll', 'Microsoft.WindowsAppRuntime.dll' }
    Verifier ($modules) 'runtime chargé'
    foreach ($m in $modules) {
        Verifier ($m.FileName.StartsWith($dossier, [StringComparison]::OrdinalIgnoreCase)) "$($m.ModuleName) vient du dossier portable"
    }
    $cxx = $p.Modules | Where-Object { $_.ModuleName -like 'vcruntime*' -and $_.FileName -notlike "$dossier*" }
    "bibliothèque C++ du système chargée : $([bool]$cxx)"
    Verifier (Test-Path (Join-Path $dossier 'Donnees')) 'données dans le dossier portable'
    'ESSAI PORTABLE RÉUSSI'
} finally {
    if ($p -and -not $p.HasExited) { Stop-Process -Id $p.Id -Force; $p.WaitForExit() }
    Start-Sleep -Milliseconds 500
    Remove-Item -Recurse -Force $base -ErrorAction SilentlyContinue
}
