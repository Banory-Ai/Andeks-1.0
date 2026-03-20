# Andeks GUI

Interface graphique Tauri pour Andeks - Moteur de recherche sémantique.

## 🚀 Démarrage rapide

### Prérequis

- Node.js 18+
- Rust + cargo
- Tauri CLI: `cargo install tauri-cli`

### Installation

```bash
cd gui
npm install
```

### Développement

```bash
npm run tauri dev
```

### Build production

```bash
npm run tauri build
```

## 📁 Structure

```
gui/
├── src/                    # Frontend React + TypeScript
│   ├── components/
│   │   ├── ui/            # Composants UI de base
│   │   ├── layout/        # Layout (Sidebar, Header)
│   │   ├── search/        # Recherche
│   │   ├── dashboard/     # Dashboard & Stats
│   │   ├── documents/     # Gestion documents
│   │   └── settings/      # Paramètres
│   ├── stores/            # Zustand stores
│   ├── types/             # TypeScript types
│   └── styles/            # Styles globaux
├── src-tauri/             # Backend Rust
│   ├── src/
│   │   ├── commands/      # Commandes Tauri
│   │   ├── state.rs       # État global
│   │   ├── models.rs      # DTOs
│   │   └── watcher.rs     # Watcher intégré
│   └── Cargo.toml
└── package.json
```

## 🎨 Design System

- **Thème**: Dark mode glassmorphism
- **Couleurs**: Fond noir pur, accents bleu/violet
- **Typographie**: Inter, tracking serré
- **Effets**: Backdrop blur, gradient borders, glow effects

## 🔌 API

### Commandes disponibles

- `search(query, hybrid, k)` - Recherche sémantique/hybride
- `load_index(path)` - Charger un index
- `import_files(files)` - Importer des fichiers
- `delete_document(path)` - Supprimer un document
- `sync_folder(folder)` - Synchroniser un dossier
- `start_watcher(folder)` - Démarrer le watcher
- `get_index_stats()` - Statistiques de l'index
