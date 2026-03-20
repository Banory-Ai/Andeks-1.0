# Guide du Mode REPL - Lemantiq v3.1

Le mode REPL (Read-Eval-Print Loop) permet d'effectuer des recherches interactives sans recharger l'index à chaque requête.

## 🚀 Avantages du REPL

- ✅ **Chargement unique** : L'index est chargé une seule fois en mémoire (~2s)
- ✅ **HNSW pré-construit** : Le graphe HNSW est construit au démarrage (~30s pour 55k vecteurs)
- ✅ **Recherches instantanées** : < 5ms pour les recherches suivantes (mode sémantique)
- ✅ **Recherches rapides** : ~50ms en mode hybride (scan complet < 200k chunks)
- ✅ **Session interactive** : Testez plusieurs requêtes sans relancer le programme

## 📖 Utilisation

### Lancement rapide (PowerShell)

```powershell
# Mode sémantique (par défaut)
.\lemantiq-repl.ps1

# Mode hybride (recommandé pour noms, codes, emails)
.\lemantiq-repl.ps1 -Hybrid

# Personnaliser le nombre de résultats
.\lemantiq-repl.ps1 -Hybrid -K 10
```

### Lancement manuel

```bash
# Mode sémantique
.\target\release\lemantiq.exe repl index.lemantiq

# Mode hybride
.\target\release\lemantiq.exe repl index.lemantiq --hybrid

# Avec options
.\target\release\lemantiq.exe repl index.lemantiq --hybrid --k 10
```

## 🎯 Modes de recherche

### Mode Sémantique (par défaut)

**Utilisation :** Requêtes conceptuelles, exploration thématique

**Avantages :**
- Comprend le sens et le contexte
- Trouve les synonymes et paraphrases
- Très rapide (< 5ms avec HNSW)

**Exemple :**
```
> comment configurer le serveur
> problèmes de performance
> guide d'installation
```

### Mode Hybride (--hybrid)

**Utilisation :** Noms propres, codes, emails, termes techniques

**Avantages :**
- Trouve les correspondances exactes
- Robuste aux erreurs OCR
- Multilingue sans pénalité
- Précision absolue (< 200k chunks)

**Exemple :**
```
> Susan Wright
> cgregory@usaid.gov
> BEDS-660102
> 202-712-5891
```

## 💡 Exemples de sessions

### Session 1 : Recherche de personnes (Hybride)

```powershell
PS> .\lemantiq-repl.ps1 -Hybrid
>>> Demarrage du REPL Lemantiq...
>>> L'index sera charge une seule fois en memoire.
>>> Mode: Hybride (Semantique + Mots-cles)
🚀 Loading index from index.lemantiq...
📦 Loaded delta: 7 inserts, 0 deletes
✅ Index loaded. Hybrid search enabled (Semantic + Keywords).
Type your query (or 'quit' to exit).

> Susan Wright
Search done in 52.341 ms
1. 3.541 – 2ED27NR7CISW7J4PHXXBZ6OFPVDFHMFB.pdf
   Susan Wright (202-...

> Katherine Kripke
Search done in 48.123 ms
1. 3.000 – 2ED27NR7CISW7J4PHXXBZ6OFPVDFHMFB.pdf
   Katherine Kripke, Julie Wallace...

> quit
```

### Session 2 : Recherche de contacts (Hybride)

```
> cgregory@usaid.gov
Search done in 51.234 ms
1. 3.000 – 2ED27NR7CISW7J4PHXXBZ6OFPVDFHMFB.pdf
   For corrections or changes, please contact Celeste Gregory, cgregory@usaid. gov...

> 202-712-0187
Search done in 49.876 ms
1. 3.000 – 2ED27NR7CISW7J4PHXXBZ6OFPVDFHMFB.pdf
   Willa Pressman at 202-712-0187...
```

### Session 3 : Recherche conceptuelle (Sémantique)

```powershell
PS> .\lemantiq-repl.ps1
>>> Mode: Semantique pur
🚀 Loading index from index.lemantiq...
✅ Index loaded. Semantic search mode.
Type your query (or 'quit' to exit).

> climate change mitigation strategies
Search done in 2.341 ms
1. 0.823 – climate_report_2023.pdf
   ...strategies for reducing greenhouse gas emissions...

> renewable energy sources
Search done in 1.892 ms
1. 0.801 – energy_policy.pdf
   ...solar, wind, and hydroelectric power generation...

> quit
```

## ⚙️ Options disponibles

| Option | Description | Défaut |
|--------|-------------|--------|
| `--hybrid` | Active la recherche hybride | Désactivé |
| `--k` | Nombre de résultats | 5 |
| `-K` (PowerShell) | Nombre de résultats | 3 |

## 🔧 Commandes REPL

| Commande | Action |
|----------|--------|
| `quit` | Quitter le REPL |
| `exit` | Quitter le REPL |
| `[Entrée vide]` | Ignorer (continuer) |

## 📊 Performance

### Temps de chargement initial

| Opération | Temps | Note |
|-----------|-------|------|
| Décompression index | ~1s | Zstd |
| Désérialisation | ~1s | Bincode |
| Construction HNSW | ~30s | Si > 1000 vecteurs |
| **Total** | **~32s** | Une seule fois |

### Temps de recherche (après chargement)

| Mode | Index 55k | Index 200k | Index 500k |
|------|-----------|------------|------------|
| Sémantique | ~2ms | ~3ms | ~5ms |
| Hybride | ~50ms | ~100ms | ~5ms (HNSW) |

## 🎓 Cas d'usage recommandés

### ✅ Utilisez le REPL pour :

1. **Exploration interactive** : Tester plusieurs requêtes sur le même corpus
2. **Démonstrations** : Montrer la recherche en temps réel
3. **Développement** : Tester des requêtes pendant le développement
4. **Analyse de données** : Explorer un dataset documentaire

### ❌ N'utilisez PAS le REPL pour :

1. **Scripts automatisés** : Utilisez la commande `search` one-shot
2. **Intégration API** : Créez un serveur HTTP avec l'index en mémoire
3. **Batch processing** : Utilisez des scripts avec `search` en boucle

## 🚨 Troubleshooting

### Le REPL est lent au démarrage

**Cause :** Construction HNSW pour un gros index

**Solution :** C'est normal. Le temps de construction est proportionnel au nombre de vecteurs :
- 10k vecteurs : ~3s
- 50k vecteurs : ~30s
- 100k vecteurs : ~1min

**Astuce :** Une fois chargé, toutes les recherches sont rapides.

### "Index introuvable"

**Cause :** Le fichier `index.lemantiq` n'existe pas

**Solution :**
```bash
# Reconstruire l'index
.\target\release\lemantiq.exe build-json pdf-segments.jsonl index.lemantiq
```

### Recherche hybride trop lente

**Cause :** Scan complet sur un gros index (> 200k chunks)

**Solution :** C'est normal si votre index dépasse 200k chunks. Le système bascule automatiquement sur HNSW au-delà de ce seuil.

**Vérification :**
```bash
.\target\release\lemantiq.exe check index.lemantiq
```

## 💡 Astuces

### Astuce 1 : Combiner les modes

Lancez deux terminaux :
- Terminal 1 : `.\lemantiq-repl.ps1` (sémantique rapide)
- Terminal 2 : `.\lemantiq-repl.ps1 -Hybrid` (précision maximale)

### Astuce 2 : Historique PowerShell

Utilisez les flèches ↑↓ pour naviguer dans l'historique des requêtes.

### Astuce 3 : Copier-coller

Vous pouvez copier-coller des requêtes longues directement dans le REPL.

### Astuce 4 : Tester les deux modes

```powershell
# Session 1 : Sémantique
PS> .\lemantiq-repl.ps1
> votre requête conceptuelle
> quit

# Session 2 : Hybride
PS> .\lemantiq-repl.ps1 -Hybrid
> votre requête avec nom/code exact
> quit
```

## 📝 Workflow recommandé

### Pour un cabinet d'avocats

1. **Indexation initiale** (une fois)
   ```bash
   python tools\extract_smart.py dossiers\ pdf-segments.jsonl
   .\target\release\lemantiq.exe build-json pdf-segments.jsonl index.lemantiq
   ```

2. **Recherche quotidienne** (REPL hybride)
   ```powershell
   .\lemantiq-repl.ps1 -Hybrid
   ```

3. **Ajout de nouveaux documents**
   ```bash
   .\target\release\lemantiq.exe insert nouveau_dossier.pdf index.lemantiq
   ```

4. **Consolidation hebdomadaire**
   ```bash
   .\target\release\lemantiq.exe consolidate index.lemantiq
   ```

### Pour un chercheur

1. **Indexation corpus**
   ```bash
   .\target\release\lemantiq.exe build-json articles.jsonl index.lemantiq
   ```

2. **Exploration thématique** (REPL sémantique)
   ```powershell
   .\lemantiq-repl.ps1
   ```

3. **Recherche de références** (REPL hybride)
   ```powershell
   .\lemantiq-repl.ps1 -Hybrid
   ```

## 🔗 Voir aussi

- [HYBRID_SEARCH.md](HYBRID_SEARCH.md) : Documentation complète de la recherche hybride
- [README.md](README.md) : Guide d'installation et utilisation générale
- [HYBRID_IMPLEMENTATION_SUMMARY.md](HYBRID_IMPLEMENTATION_SUMMARY.md) : Détails techniques
