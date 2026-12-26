# Essai de l'interface WinUI par UI Automation (CI, windows-latest) :
# momentum-winui --demo (casque simulé, aucun service), chaque page ouverte
# par la navigation et reconnue à son repère, puis l'anti-vent simulé
# basculé et relu à l'affichage. Capture de la fenêtre en cas d'échec.
#
# Usage : .\scripts\essai-interface-winui.ps1 -Exe target\debug\momentum-winui.exe [-Langue en]
# -Langue : langue de l'interface (fr par défaut, en) ; les noms cherchés
# suivent.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [string]$Capture = 'essai-interface-winui.png',
    [string]$DossierCaptures,
    [ValidateSet('fr', 'en')][string]$Langue = 'fr'
)
$env:OPENHEADSET_LANG = $Langue
$NomAntiVent = @{ fr = 'Anti-vent'; en = 'Anti-wind' }[$Langue]

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing
if ($DossierCaptures) {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class FenetreCapture {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rectangle {
        public int Left, Top, Right, Bottom;
    }

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(
        IntPtr hWnd, IntPtr hWndInsertAfter, int x, int y, int cx, int cy, uint flags);

    [DllImport("dwmapi.dll")]
    public static extern int DwmGetWindowAttribute(
        IntPtr hWnd, int attribute, out Rectangle value, int size);
}
'@
}
$AE = [System.Windows.Automation.AutomationElement]
$Scope = [System.Windows.Automation.TreeScope]

function Find-First($root, $property, $value, [int]$secondes = 10) {
    $condition = New-Object System.Windows.Automation.PropertyCondition($property, $value)
    $limite = (Get-Date).AddSeconds($secondes)
    do {
        $trouve = $root.FindFirst($Scope::Descendants, $condition)
        if ($trouve) { return $trouve }
        Start-Sleep -Milliseconds 300
    } while ((Get-Date) -lt $limite)
    return $null
}

# Interrupteur par son nom accessible : l'étiquette voisine porte le même
# nom, seul l'interrupteur sait basculer (TogglePattern).
function Find-Toggle($root, $name, [int]$secondes = 10) {
    $condition = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition($AE::NameProperty, $name)),
        (New-Object System.Windows.Automation.PropertyCondition($AE::IsTogglePatternAvailableProperty, $true)))
    $limite = (Get-Date).AddSeconds($secondes)
    do {
        $trouve = $root.FindFirst($Scope::Descendants, $condition)
        if ($trouve) { return $trouve }
        Start-Sleep -Milliseconds 300
    } while ((Get-Date) -lt $limite)
    return $null
}

function Save-Capture($handle, $destination) {
    $r = $AE::FromHandle($handle).Current.BoundingRectangle
    $x = [int]$r.X
    $y = [int]$r.Y
    $w = [int]$r.Width
    $h = [int]$r.Height
    if ($DossierCaptures) {
        # Cadre visible DWM (9), hors bordures invisibles et ombre.
        $dwm = [FenetreCapture+Rectangle]::new()
        $code = [FenetreCapture]::DwmGetWindowAttribute($handle, 9, [ref]$dwm, 16)
        if ($code -ne 0) { throw "Cadre de la fenêtre de démonstration indisponible : $code" }
        $x, $y = $dwm.Left, $dwm.Top
        $w, $h = ($dwm.Right - $dwm.Left), ($dwm.Bottom - $dwm.Top)
        $zone = [System.Windows.Forms.Screen]::FromHandle($handle).WorkingArea
        if ($x -lt $zone.Left -or $y -lt $zone.Top -or ($x + $w) -gt $zone.Right -or ($y + $h) -gt $zone.Bottom) {
            throw "Fenêtre hors de la zone de travail : $x, $y, $w, $h"
        }
    }
    $bmp = [System.Drawing.Bitmap]::new($w, $h)
    try {
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        try {
            $g.CopyFromScreen($x, $y, 0, 0, $bmp.Size)
            $bmp.Save($destination, [System.Drawing.Imaging.ImageFormat]::Png)
        } finally {
            $g.Dispose()
        }
    } finally {
        $bmp.Dispose()
    }
}

if ($DossierCaptures) { New-Item -ItemType Directory -Force $DossierCaptures | Out-Null }
$p = Start-Process $Exe -ArgumentList '--demo' -PassThru
try {
    $limite = (Get-Date).AddSeconds(30)
    while ($p.MainWindowHandle -eq 0 -and (Get-Date) -lt $limite) {
        Start-Sleep -Milliseconds 500
        $p.Refresh()
    }
    if ($p.MainWindowHandle -eq 0) { throw "fenêtre de WinUI introuvable" }
    if ($DossierCaptures) {
        $zone = [System.Windows.Forms.Screen]::FromHandle($p.MainWindowHandle).WorkingArea
        $w = [Math]::Min(1080, $zone.Width - 32)
        $h = [Math]::Min(820, $zone.Height - 32)
        # SWP_NOZORDER | SWP_NOACTIVATE. Seule la fenêtre de démo est déplacée.
        if (-not [FenetreCapture]::SetWindowPos($p.MainWindowHandle, [IntPtr]::Zero, ($zone.Left + 16), ($zone.Top + 16), $w, $h, 0x14)) {
            throw 'Impossible de placer la fenêtre de démonstration dans la zone de travail'
        }
    }
    $fenetre = $AE::FromHandle($p.MainWindowHandle)
    try {
        $pages = 'accueil', 'son', 'scenes', 'batterie', 'audio', 'reglages', 'apropos'
        foreach ($tag in $pages) {
            $item = Find-First $fenetre $AE::AutomationIdProperty "nav-$tag"
            if (-not $item) { throw "élément de navigation nav-$tag introuvable" }
            $item.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
            if (-not (Find-First $fenetre $AE::AutomationIdProperty "page-$tag")) {
                throw "page $tag non affichée après la navigation"
            }
            "page $tag : affichée"
            # Fenêtre large : le menu est déplié (libellés visibles), même si
            # WinUI l'a signalé replié avant de connaître la largeur.
            if ($tag -eq 'accueil') {
                $limite = (Get-Date).AddSeconds(5)
                do {
                    $menu = $item.Current.BoundingRectangle
                    $deplie = $menu.Width -gt 3 * $menu.Height
                    if (-not $deplie) { Start-Sleep -Milliseconds 200 }
                } while (-not $deplie -and (Get-Date) -lt $limite)
                $large = $fenetre.Current.BoundingRectangle.Width
                if (-not $deplie -and $large -gt 28 * $menu.Height) { throw "menu replié dans une fenêtre large ($large px)" }
                "menu déplié : $deplie"
            }
            if ($DossierCaptures) {
                Start-Sleep -Milliseconds 700
                Save-Capture $p.MainWindowHandle (Join-Path $DossierCaptures "winui-$tag-$Langue.png")
            }
        }
        # Réglage simulé : l'anti-vent change, l'affichage le relit.
        $item = Find-First $fenetre $AE::AutomationIdProperty 'nav-accueil'
        $item.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
        $interrupteur = Find-Toggle $fenetre $NomAntiVent
        if (-not $interrupteur) { throw "interrupteur « $NomAntiVent » introuvable (nom accessible)" }
        $bascule = $interrupteur.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
        $avant = $bascule.Current.ToggleState
        $bascule.Toggle()
        $limite = (Get-Date).AddSeconds(10)
        do {
            Start-Sleep -Milliseconds 300
            $interrupteur = Find-Toggle $fenetre $NomAntiVent
            $apres = $interrupteur.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Current.ToggleState
        } while ($apres -eq $avant -and (Get-Date) -lt $limite)
        if ($apres -eq $avant) { throw "anti-vent simulé non relu à l'affichage ($avant)" }
        "anti-vent : $avant -> $apres"
        'ESSAI INTERFACE WINUI RÉUSSI'
    } catch {
        try { Save-Capture $p.MainWindowHandle $Capture }
        catch { Write-Warning "Capture impossible : $_" }
        throw
    }
} finally {
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
}
