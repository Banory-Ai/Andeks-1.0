# Script pour lancer Andeks GUI en mode développement
# Usage: .\start-dev.ps1

Write-Host "🚀 Démarrage d'Andeks GUI..." -ForegroundColor Cyan
Write-Host ""

# Vérifier que nous sommes dans le bon dossier
if (-not (Test-Path "package.json")) {
    Write-Host "❌ Erreur: Exécutez ce script depuis le dossier gui/" -ForegroundColor Red
    exit 1
}

# Lancer Tauri dev
npm run tauri dev
