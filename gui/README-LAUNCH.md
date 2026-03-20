# 🚀 Lancer Andeks GUI

## Prérequis

- Node.js 18+ installé
- Rust + cargo installés
- Le projet principal Andeks compilé (`cargo build --release` à la racine)

## Lancement en mode développement

### Option 1: PowerShell (Windows)

```powershell
cd gui
.\start-dev.ps1
```

### Option 2: Manuellement

```bash
cd gui
npm install
npm run tauri dev
```

## Premier lancement

⚠️ **Le premier build prend 5-10 minutes** car Rust doit compiler ~600 crates.

Les builds suivants sont beaucoup plus rapides (~10-30 secondes).

## Ce qui se passe

1. **Vite démarre** le serveur frontend sur http://localhost:1420/
2. **Cargo compile** le backend Rust (src-tauri/)
3. **La fenêtre Tauri** s'ouvre automatiquement quand tout est prêt

## Build production

```bash
cd gui
npm run tauri build
```

L'exécutable sera dans `src-tauri/target/release/andeks-gui.exe`
