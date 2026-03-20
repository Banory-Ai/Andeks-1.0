# Résumé de l'implémentation Recherche Hybride v3.1

## ✅ Fonctionnalités implémentées

### 1. Architecture "Boost Only"
- **Principe** : Score sémantique + bonus lexical (pas de pénalité)
- **Multilingue** : Document anglais avec requête française garde son score sémantique
- **Paliers** :
  - Match parfait (≥99%) : +3.0
  - Match fort (>60%) : +0.2
  - Match faible (>0%) : +0.05

### 2. Normalisation OCR
- **Double vérification** : Exact OU alphanumérique
- **Exemples résolus** :
  - `cgregory@usaid.gov` trouve `cgregory@usaid. gov` ✅
  - `202-712-5891` trouve `202- 712- 5891` ✅

### 3. Seuil Adaptatif (200k chunks)
- **< 200k** : Scan complet vectoriel (précision 100%)
- **≥ 200k** : HNSW (performance)
- **Votre index (55k)** : Mode scan complet activé

### 4. Filtrage Stop-Words
- Ignore les mots < 4 lettres
- Évite le bruit des mots de liaison ("de", "la", "pour")

## 🎯 Tests réussis

| Test | Résultat | Score |
|------|----------|-------|
| `cgregory@usaid.gov` | ✅ Top 1 | 3.000 |
| `Susan Wright` | ✅ Top 1 | 3.541 |
| `rust` (mot exact) | ✅ Top 1-3 | 3.0+ |

## 📁 Fichiers modifiés

1. **src/bm25.rs** : Module BM25 (non utilisé finalement, remplacé par scan direct)
2. **src/search.rs** : 
   - Fonction `calculate_lexical_score` (normalisation OCR)
   - Méthode `search_hybrid` (seuil adaptatif + boost)
3. **src/lib.rs** : Ajout du champ `bm25` (pour compatibilité future)
4. **src/index.rs** : Construction BM25 lors de l'indexation
5. **src/bin/lemantiq.rs** : Flag `--hybrid` ajouté

## 📖 Documentation

- **HYBRID_SEARCH.md** : Documentation complète (262 lignes)
  - Architecture détaillée
  - Exemples d'usage
  - Benchmarks
  - Cas d'usage résolus
  - Détails techniques

## 🚀 Utilisation

```bash
# Recherche hybride (recommandé pour noms, codes, emails)
.\target\release\lemantiq.exe search "votre requête" index.lemantiq --hybrid

# Exemples
.\target\release\lemantiq.exe search "Susan Wright" index.lemantiq --hybrid
.\target\release\lemantiq.exe search "cgregory@usaid.gov" index.lemantiq --hybrid
```

## ⚙️ Configuration

### Ajuster le seuil (optionnel)

Pour forcer le scan complet même sur de gros index :

```rust
// src/search.rs, ligne 156
const BRUTE_FORCE_THRESHOLD: usize = 500_000; // Au lieu de 200_000
```

Puis recompiler :
```bash
cargo build --release --features multilingual
```

## 📊 Performance mesurée

| Opération | Temps | Index 55k chunks |
|-----------|-------|------------------|
| Chargement | ~2s | Décompression |
| Construction HNSW | ~30s | Une fois |
| Recherche hybride | ~50ms | Scan complet |
| Recherche sémantique | ~2ms | HNSW |

## 🎓 Leçons apprises

1. **HNSW est approximatif** : Peut rater des documents mal classés sémantiquement
2. **Le scan complet est viable** : < 200k chunks = < 100ms sur PC moderne
3. **OCR est imparfait** : Normalisation alphanumérique essentielle
4. **Boost Only > Moyenne pondérée** : Préserve le multilingue
5. **Stop-words < 4 lettres** : Réduit drastiquement le bruit

## ✨ Prochaines étapes possibles

- [ ] Mode REPL avec `--hybrid` par défaut
- [ ] Ajuster les paliers de bonus selon les retours utilisateurs
- [ ] Ajouter des métriques de performance dans les logs
- [ ] Support de patterns regex pour les codes (optionnel)
