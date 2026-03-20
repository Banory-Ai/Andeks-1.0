# Andeks - Moteur de Recherche Sémantique Offline

**Version 3.1.0** | Rust + Tauri | Recherche hybride (Sémantique + Lexicale)

---

## 🎯 Vue d'ensemble

Andeks est un moteur de recherche sémantique **100% offline** optimisé pour les documents professionnels. Il combine :

- ✅ **Recherche sémantique** (Multilingual-E5-small)
- ✅ **Recherche lexicale** (BM25)
- ✅ **Indexation parallèle** (Rayon - utilise tous les cœurs CPU)
- ✅ **Surveillance temps réel** (FileSystemWatcher PowerShell)
- ✅ **Multi-format** : PDF, DOCX, XLSX, TXT
- ✅ **Interface GUI** (Tauri) + CLI

---

## 🚀 Démarrage Rapide (5 minutes)

### 1. Prérequis

- **Rust** : `rustup` installé
- **Windows** : PowerShell 5.1+
- **Espace disque** : ~500 MB pour les modèles

### 2. Installation

```powershell
# Cloner le projet
cd C:\Users\xxx\Downloads\Andeks-v1

# Compiler en mode release (optimisé)
cargo build --release

# L'exécutable sera dans: target\release\lemantiq.exe
```

### 3. Lancer le Watcher (Surveillance Automatique)

```powershell
# Éditer watcher-simple.ps1 pour configurer vos chemins
# Puis lancer:
powershell.exe -ExecutionPolicy Bypass -File watcher-simple.ps1
```

**C'est tout !** Vos fichiers sont maintenant surveillés en temps réel.

---

## 📚 Fonctionnalités

### Recherche

- **Sémantique** : Comprend le sens, pas juste les mots-clés
- **Hybride** : Combine sémantique + lexical pour une précision maximale
- **Multilingue** : Français, Anglais, et 100+ langues
- **Rapide** : < 100ms pour 100k chunks (avec HNSW)

### Indexation

- **Parallèle** : Utilise tous les cœurs CPU (4-16x plus rapide)
- **Incrémentale** : Ajout/suppression sans reconstruction complète
- **Formats supportés** :
  - PDF (via pdfium-render - moteur Chrome)
  - DOCX (via docx-rs)
  - XLSX (via calamine)
  - TXT (UTF-8)

### Surveillance Temps Réel

- **Détection automatique** : Création, modification, suppression, renommage
- **Indexation instantanée** : < 1 seconde par fichier
- **Robuste** : Gestion des erreurs, debouncing, redémarrage auto

---

## 🛠️ Utilisation

### CLI (Command Line Interface)

#### Indexation initiale

```powershell
# Synchroniser un dossier (détecte nouveaux fichiers et suppressions)
.\target\release\lemantiq.exe sync "C:\MesDocuments" index.lemantiq
```

#### Recherche

```powershell
# Recherche sémantique simple
.\target\release\lemantiq.exe search "GDPR compliance" index.lemantiq

# Recherche hybride (recommandé)
.\target\release\lemantiq.exe search "data protection" index.lemantiq --hybrid -k 10

# Mode REPL (interactif)
.\target\release\lemantiq.exe repl index.lemantiq --hybrid
```

#### Gestion de l'index

```powershell
# Vérifier l'intégrité
.\target\release\lemantiq.exe check index.lemantiq

# Ajouter un fichier
.\target\release\lemantiq.exe insert "document.pdf" index.lemantiq

# Supprimer un document
.\target\release\lemantiq.exe delete "C:\path\to\document.pdf" index.lemantiq

# Consolider (optimiser l'index)
.\target\release\lemantiq.exe consolidate index.lemantiq
```

### GUI (Interface Graphique)

```powershell
cd gui
npm install
npm run tauri dev
```

L'interface Tauri offre :
- Recherche interactive
- Statistiques de l'index
- Import de fichiers par glisser-déposer
- Synchronisation de dossiers
- Dashboard avec métriques

---

## 🔧 Watcher - Surveillance Automatique

### Configuration

Trois scripts sont disponibles :

1. **`watcher-simple.ps1`** ✅ **Recommandé pour débuter**
   - Configuration minimale
   - Détection création/suppression
   - Testé et validé

2. **`andeks-watcher.ps1`**
   - Version complète avec tous les événements
   - Modification, renommage, debouncing
   - Interface colorée

3. **`start-watcher.ps1`**
   - Assistant de configuration interactive
   - Compile automatiquement si nécessaire
   - Crée l'index initial

### Utilisation

```powershell
# 1. Éditer le script pour configurer vos chemins
# Exemple dans watcher-simple.ps1:
$watchFolder = "C:\Users\xxx\Documents\MesPDFs"
$indexPath = "C:\Andeks\index.lemantiq"

# 2. Lancer
powershell.exe -ExecutionPolicy Bypass -File watcher-simple.ps1

# 3. Minimiser la fenêtre (ne pas fermer)
```

### Installation comme Service Windows

```powershell
# Exécuter en tant qu'administrateur
.\install-watcher-task.ps1

# Le watcher démarrera automatiquement à chaque connexion
```

### Consolidation Automatique (Recommandé)

```powershell
# Planifier consolidate-weekly.bat tous les dimanches à 3h
# Via le Planificateur de tâches Windows
```

---

## 📊 Performance

### Benchmarks (PC Standard - 8 cœurs)

| Opération | Temps | Détails |
|-----------|-------|---------|
| Indexation (1 PDF 10 pages) | < 1s | Extraction + Embedding + Écriture |
| Indexation parallèle (100 PDFs) | ~2 min | 8 threads simultanés |
| Recherche (100k chunks) | < 100ms | Avec HNSW |
| Recherche (10k chunks) | < 20ms | Scan complet |
| Détection fichier (watcher) | < 100ms | Temps réel |
| Consolidation (10k docs) | 5-10s | Optimisation complète |

### Optimisations Implémentées

- ✅ **Rayon** : Parallélisation automatique sur tous les cœurs
- ✅ **HNSW** : Index vectoriel pour recherche rapide (> 1000 chunks)
- ✅ **BM25** : Index lexical optimisé
- ✅ **Compression** : Zstd niveau 3 (ratio ~10:1)
- ✅ **Delta files** : Écriture incrémentale sans reconstruction
- ✅ **Path normalization** : Détection robuste des suppressions

---

## 🏗️ Architecture

### Structure du Projet

```
Andeks-v1/
├── src/
│   ├── lib.rs              # API publique
│   ├── index.rs            # Indexation (sync_directory, import_xxx)
│   ├── search.rs           # Recherche (LoadedIndex, hybrid search)
│   ├── embed.rs            # Embeddings (Multilingual-E5)
│   ├── bm25.rs             # Index lexical
│   ├── hnsw_index.rs       # Index vectoriel HNSW
│   ├── smart_chunk.rs      # Découpage intelligent
│   ├── pdf_extract.rs      # Extraction PDF (pdfium)
│   ├── docx_extract.rs     # Extraction DOCX
│   ├── xlsx_extract.rs     # Extraction XLSX
│   └── bin/
│       └── lemantiq.rs     # CLI
├── gui/
│   ├── src-tauri/          # Backend Tauri
│   └── src/                # Frontend (HTML/CSS/JS)
├── watcher-simple.ps1      # Watcher minimaliste ✅
├── andeks-watcher.ps1      # Watcher complet
├── start-watcher.ps1       # Assistant configuration
├── install-watcher-task.ps1 # Installation service
├── consolidate-weekly.bat  # Script consolidation
├── WATCHER_GUIDE.md        # Guide du watcher
└── TEST_REPORT.md          # Rapport de tests

```

### Flux de Données

```
Fichier ajouté
    ↓
FileSystemWatcher (PowerShell)
    ↓
lemantiq.exe insert
    ↓
Extraction (PDF/DOCX/XLSX/TXT) [Parallèle via Rayon]
    ↓
Chunking intelligent (smart_chunk)
    ↓
Embedding (Multilingual-E5-small)
    ↓
Écriture Delta (.lemantiq.delta)
    ↓
Index mis à jour (soft-delete pour suppressions)
```

---

## 🧪 Tests Validés

### Test 1 : Indexation Parallèle ✅

- **Corpus** : 8 fichiers (test_corpus)
- **Résultat** : 166 chunks extraits
- **Temps** : < 1 minute
- **Threads** : 8 (tous les cœurs utilisés)

### Test 2 : Watcher - Création ✅

- **Action** : Création de `andeks-test.txt`
- **Détection** : < 100ms
- **Indexation** : Automatique
- **Log** : `[+] Créé: andeks-test.txt`

### Test 3 : Watcher - Suppression ✅

- **Action** : Suppression de `andeks-test.txt`
- **Détection** : < 100ms
- **Mise à jour index** : Automatique
- **Log** : `[-] Supprimé: andeks-test.txt`

### Test 4 : Stabilité ✅

- **Durée** : 1h37m+ de fonctionnement continu
- **Événements** : Multiples créations/suppressions
- **Erreurs** : 0
- **Mémoire** : Stable (~20 MB)

---

## 📖 Documentation Complète

- **[WATCHER_GUIDE.md](WATCHER_GUIDE.md)** : Guide complet du système de surveillance
- **[TEST_REPORT.md](TEST_REPORT.md)** : Rapport détaillé des tests
- **[FEATURE_MAPPING.md](FEATURE_MAPPING.md)** : Mapping des fonctionnalités

---

## 🐛 Dépannage

### Le watcher ne détecte pas les fichiers

1. Vérifier que le script est toujours actif (fenêtre PowerShell ouverte)
2. Vérifier les chemins dans le script
3. Vérifier que l'extension du fichier est supportée (PDF, DOCX, XLSX, TXT)

### L'index est corrompu

```powershell
# Vérifier l'intégrité
.\target\release\lemantiq.exe check index.lemantiq

# Si corrompu, reconstruire
.\target\release\lemantiq.exe sync "C:\VosDocs" index.lemantiq
```

### Erreur "Le fichier spécifié est introuvable"

L'index principal n'existe pas. Solutions :
1. Lancer `sync` pour créer l'index initial
2. Ou attendre que le watcher accumule des deltas et consolider

### Performance lente

```powershell
# Consolider l'index (optimise)
.\target\release\lemantiq.exe consolidate index.lemantiq

# Vérifier la taille du delta
Get-Item index.lemantiq.delta

# Si > 10% de l'index principal, consolider
```

---

## 🔐 Sécurité & Confidentialité

- ✅ **100% Offline** : Aucune donnée envoyée sur Internet
- ✅ **Local** : Tous les modèles et données restent sur votre machine
- ✅ **Pas de télémétrie** : Aucun tracking
- ✅ **Open Source** : Code auditable

---

## 🚦 Roadmap

### Implémenté ✅

- [x] Recherche sémantique multilingue
- [x] Recherche hybride (sémantique + lexicale)
- [x] Indexation parallèle (Rayon)
- [x] Surveillance temps réel (Watcher)
- [x] Support multi-format (PDF, DOCX, XLSX, TXT)
- [x] Interface GUI (Tauri)
- [x] CLI complet
- [x] Gestion incrémentale (delta files)
- [x] Détection suppressions/déplacements

### En Cours 🚧

- [ ] Détection modifications de fichiers (mtime)
- [ ] Interface GUI pour le watcher
- [ ] Métriques et statistiques avancées

### Futur 🔮

- [ ] Support OCR pour PDFs scannés
- [ ] Export résultats (JSON, CSV)
- [ ] API REST
- [ ] Support d'autres formats (PPT, HTML, Markdown)

---

## 📝 Changelog

### v3.1.0 (2025-12-08)

**Nouvelles fonctionnalités** :
- ✅ Indexation parallèle avec Rayon (4-16x plus rapide)
- ✅ Système de surveillance temps réel (Watcher PowerShell)
- ✅ Commande `sync` pour synchronisation intelligente
- ✅ Détection automatique des fichiers supprimés/déplacés
- ✅ Path normalization pour Windows (robuste)

**Optimisations** :
- ✅ Écriture batchée des deltas (thread dédié)
- ✅ Refactoring des fonctions `import_xxx` (retournent `Vec<DeltaEntry>`)
- ✅ CLI simplifié (plus de dépendance Python)

**Corrections** :
- ✅ Fix : Reload index après import/sync/delete
- ✅ Fix : Détection suppressions avec chemins Windows
- ✅ Fix : Lifetime errors dans sync_directory

---

## 👥 Contribution

Contributions bienvenues ! Voir `CONTRIBUTING.md` pour les guidelines.

---

## 📄 Licence

MIT License - Voir `LICENSE` pour détails.

---

## 🙏 Remerciements

- **Modèle** : [Multilingual-E5-small](https://huggingface.co/intfloat/multilingual-e5-small) (Microsoft)
- **PDF** : [pdfium-render](https://github.com/ajrcarey/pdfium-render) (Google Chrome PDF engine)
- **HNSW** : [hnsw_rs](https://github.com/jean-pierreBoth/hnswlib-rs)
- **Framework** : [Tauri](https://tauri.app/)

---

**Développé avec ❤️ par l'équipe Andeks**

Pour toute question : Consultez la documentation ou ouvrez une issue sur GitHub.