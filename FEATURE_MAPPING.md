# 🗺️ Mapping des Fonctionnalités Lemantiq → Andeks

## Vue d'ensemble

| Statut | Signification |
|--------|--------------|
| ✅ | Implémenté dans l'interface |
| ⚠️ | Partiellement implémenté |
| ❌ | Non exposé dans l'interface |
| 🔧 | À implémenter |

---

## 📊 1. Recherche (Search)

### 1.1 Modes de recherche

| Fonctionnalité | CLI | GUI Actuel | Comment activer |
|---------------|-----|------------|-----------------|
| **Recherche sémantique** | `lemantiq search "query"` | ✅ | Barre de recherche en haut |
| **Recherche hybride** (Sémantique + Lexicale) | `--hybrid` | ✅ (par défaut) | Toujours actif |
| **Recherche précise** (re-scoring) | `--precise` | ❌ | À ajouter via toggle |
| **Nombre de résultats** | `-k 20` | ⚠️ (fixé à 20) | À ajouter via slider/input |

### 1.2 Actions sur l'interface recherche

```
┌─────────────────────────────────────────────────────────────────┐
│  🔍 [Search query...]                                           │
│                                                                 │
│  ☑ Hybrid Search    ☐ Precise Mode    Results: [20 ▼]          │
└─────────────────────────────────────────────────────────────────┘
```

**Backend à ajouter dans `gui/src-tauri/src/lib.rs`** :

```rust
#[tauri::command]
async fn search_with_options(
    query: String, 
    hybrid: bool, 
    precise: bool, 
    k: usize,
    state: State<'_, AppState>
) -> Result<Vec<SearchResult>, String>
```

---

## 📁 2. Gestion des Documents

### 2.1 Import de fichiers

| Fonctionnalité | CLI | GUI Actuel | Comment activer |
|---------------|-----|------------|-----------------|
| **Import PDF** | `lemantiq insert file.pdf` | ⚠️ (fonction existe) | Ajouter bouton "Import PDF" |
| **Import DOCX** | Via `import_docx()` | ❌ | Exposer via commande Tauri |
| **Import XLSX** | Via `import_xlsx()` | ❌ | Exposer via commande Tauri |
| **Import TXT** | Via `import_txt()` | ❌ | Exposer via commande Tauri |
| **Sync dossier** | Via `sync_directory()` | ✅ | Boutons "Folder" + "Sync" |

### 2.2 Backend à ajouter

```rust
#[tauri::command]
async fn import_file(file_path: String) -> Result<String, String> {
    // Détecte extension et appelle la bonne fonction
    match extension {
        "pdf" => lemantiq::import_pdf(...),
        "docx" => lemantiq::import_docx(...),
        "xlsx" => lemantiq::import_xlsx(...),
        "txt" => lemantiq::import_txt(...),
    }
}
```

---

## 🗑️ 3. Suppression de Documents

| Fonctionnalité | CLI | GUI Actuel | Comment activer |
|---------------|-----|------------|-----------------|
| **Soft-delete** (marquage) | `lemantiq delete "path"` | ❌ | Ajouter bouton "Delete" par résultat |
| **Hard-delete** (consolidation) | `lemantiq consolidate` | ❌ | Ajouter dans Settings |

### Interface suggérée

Dans chaque résultat de recherche :
```
┌─────────────────────────────────────────────────────────────────┐
│  📄 C:\Users\...\document.pdf                           370.0% │
│  Contenu du snippet...                                          │
│                                                                 │
│  [🔗 Open] [📋 Copy Path] [🗑️ Delete]                          │
└─────────────────────────────────────────────────────────────────┘
```

**Backend** :

```rust
#[tauri::command]
async fn delete_document(doc_path: String, index_path: String) -> Result<String, String> {
    let entry = lemantiq::DeltaEntry::Delete { doc: doc_path.clone() };
    lemantiq::append_delta(&PathBuf::from(index_path), &entry)?;
    Ok(format!("Document marked for deletion: {}", doc_path))
}
```

---

## 🔧 4. Maintenance de l'Index

| Fonctionnalité | CLI | GUI Actuel | Comment activer |
|---------------|-----|------------|-----------------|
| **Construire index** | `lemantiq index dir/ out.lemantiq` | ❌ | Ajouter page "Build Index" |
| **Construire depuis JSONL** | `lemantiq build-json file.jsonl out.lemantiq` | ❌ | Pour utilisateurs avancés |
| **Vérifier intégrité** | `lemantiq check index.lemantiq` | ❌ | Ajouter dans Dashboard |
| **Consolider delta** | `lemantiq consolidate` | ❌ | Ajouter bouton "Optimize Index" |
| **Exporter chunks** | `lemantiq export-file "pattern"` | ❌ | Fonctionnalité avancée |

### Interface Settings suggérée

```
┌─────────────────────────────────────────────────────────────────┐
│  ⚙️ Settings                                                    │
│                                                                 │
│  📂 Index Path: [C:/Users/.../index.lemantiq        ] [Browse]  │
│                                                                 │
│  🔧 Maintenance                                                 │
│  ├── [Check Integrity]  Vérifie que l'index n'est pas corrompu │
│  ├── [Consolidate]      Applique les deltas et optimise        │
│  └── [Rebuild Index]    Reconstruit l'index depuis zéro        │
│                                                                 │
│  ⚡ Performance                                                 │
│  ├── HNSW enabled: ✅ (auto pour >1000 vecs)                   │
│  └── Parallel search: ✅                                        │
└─────────────────────────────────────────────────────────────────┘
```

---

## 📈 5. Statistiques et Monitoring

| Fonctionnalité | Backend | GUI Actuel | Comment activer |
|---------------|---------|------------|-----------------|
| **Nombre de documents** | `index.docs.len()` | ✅ | Dashboard |
| **Nombre de chunks** | `index.chunks.len()` | ❌ | À ajouter |
| **Taille de l'index** | `fs::metadata(path)` | ❌ | À ajouter |
| **État HNSW** | `loaded.hnsw.is_some()` | ❌ | À ajouter |
| **Documents en delta** | Lire fichier `.delta` | ❌ | À ajouter |

### Backend étendu

```rust
#[derive(Serialize)]
struct IndexStats {
    total_docs: usize,
    total_chunks: usize,
    index_size_mb: f64,
    hnsw_enabled: bool,
    pending_deltas: usize,
    deleted_docs: usize,
}

#[tauri::command]
fn get_detailed_stats(state: State<'_, AppState>) -> Result<IndexStats, String>
```

---

## 🔍 6. Fonctionnalités de Recherche Avancées

### 6.1 Algorithmes disponibles

| Algorithme | Description | Quand utilisé |
|------------|-------------|---------------|
| **Brute Force** | Scan complet (précis) | < 200k chunks |
| **HNSW** | Approximate NN (rapide) | ≥ 200k chunks |
| **BM25** | Recherche lexicale | Mode hybride |

### 6.2 Tolérance OCR

Le système "Robust Lexical" est **automatiquement actif** et permet de trouver :
- `202-123` avec la requête `202123`
- `usaid. gov` avec la requête `usaid.gov`

---

## 🎛️ 7. Plan d'implémentation UI

### Phase 1 : Fonctionnalités essentielles (Quick Wins)

1. **Toggle Hybrid/Semantic** dans la barre de recherche
2. **Slider "Nombre de résultats"** (5, 10, 20, 50)
3. **Bouton "Import File"** avec support multi-format
4. **Affichage du nombre de chunks** dans le Dashboard

### Phase 2 : Gestion des documents

5. **Page "Documents"** avec liste des fichiers indexés
6. **Bouton "Delete"** par document
7. **Bouton "Consolidate"** dans Settings

### Phase 3 : Configuration avancée

8. **Sélection du chemin de l'index** (actuellement hardcodé)
9. **Page "Build New Index"** 
10. **Export CSV** des chunks d'un fichier

---

## 🏗️ Architecture Tauri Commands

### Commandes existantes

```rust
greet(name: &str) -> String                              // Test
get_stats() -> String                                    // Nb docs
search(query: String) -> Vec<SearchResult>               // Recherche hybride
import_pdf_file(file_path: String) -> String             // Import PDF
sync_folder(folder_path: String) -> String               // Sync dossier
```

### Commandes à ajouter

```rust
// Recherche avec options
search_advanced(query: String, options: SearchOptions) -> Vec<SearchResult>

// Import multi-format
import_file(file_path: String) -> ImportResult

// Suppression
delete_document(doc_path: String) -> String

// Statistiques détaillées
get_detailed_stats() -> IndexStats

// Maintenance
check_integrity() -> IntegrityResult
consolidate_index() -> String

// Configuration
set_index_path(path: String) -> String
get_index_path() -> String

// Liste des documents
list_documents(page: usize, limit: usize) -> DocumentList
```

---

## 📝 Configuration du chemin de l'index

**Problème actuel** : Le chemin est hardcodé dans `lib.rs` :
```rust
let index_path = PathBuf::from("C:/Users/xxx/Downloads/Andeks-v1/index.lemantiq");
```

**Solution** : Stocker dans un fichier de configuration et permettre la modification via Settings.

```rust
use std::sync::RwLock;

struct AppConfig {
    index_path: RwLock<PathBuf>,
}

#[tauri::command]
fn set_index_path(state: State<'_, AppConfig>, path: String) -> Result<(), String> {
    *state.index_path.write().unwrap() = PathBuf::from(path);
    // Recharger l'index
    Ok(())
}
```

---

## ✅ Résumé des priorités

| Priorité | Fonctionnalité | Effort | Impact |
|----------|---------------|--------|--------|
| 🔴 Haute | Toggle recherche hybride/sémantique | Faible | Élevé |
| 🔴 Haute | Import multi-format (DOCX, XLSX, TXT) | Moyen | Élevé |
| 🟡 Moyenne | Suppression de documents | Moyen | Moyen |
| 🟡 Moyenne | Statistiques détaillées | Faible | Moyen |
| 🟡 Moyenne | Configuration du chemin d'index | Moyen | Élevé |
| 🟢 Basse | Mode précis (re-scoring) | Faible | Faible |
| 🟢 Basse | Export CSV | Faible | Faible |
| 🟢 Basse | Build index depuis UI | Élevé | Moyen |
