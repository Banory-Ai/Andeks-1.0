# lemantiq Insert - Insertion Incrémentale

## Objectif

Ajouter un nouveau document à un index existant en < 1 seconde, sans tout reconstruire.

## Architecture

### Format Delta
- `index.lemantiq` : Index principal (compressé)
- `index.lemantiq.delta` : Nouveaux vecteurs à insérer (append-only)
- Format delta : `[u32 len][bincode(DeltaEntry)]` répété

### Flux de Données

```
PDF → extract_smart.py → JSONL → smart_chunk → embed → delta file
```

## Utilisation

### Insérer un nouveau PDF

```bash
./target/release/lemantiq insert mon_fichier.pdf index.lemantiq
```

### Supprimer un document

```bash
# Soft-delete (instantané, réversible via consolidate)
./target/release/lemantiq delete "C:\Users\xxx\docs\rapport.pdf" index.lemantiq
```

**Important**: Le chemin doit correspondre **exactement** au chemin stocké dans l'index. Pour trouver le chemin exact :

```bash
# Chercher le document pour voir son chemin exact
./target/release/lemantiq search "rapport" index.lemantiq
```

### Ce qui se passe

1. **Extraction** : `tools/extract_smart.py` extrait le texte via PyMuPDF
2. **Chunking** : Application de `smart_chunk` pour découper intelligemment
3. **Embedding** : Génération des vecteurs via ONNX (8ms/chunk)
4. **Delta** : Ajout à `index.lemantiq.delta` (append-only, très rapide)

### Recherche après insertion

```bash
# Le REPL charge automatiquement le delta
./target/release/lemantiq repl index.lemantiq

# Ou recherche one-shot
./target/release/lemantiq search "query" index.lemantiq
```

Le delta est automatiquement fusionné en mémoire lors du chargement.

## Performance

- **Extraction** : ~0.15s (PyMuPDF)
- **Chunking** : ~0.05s
- **Embedding** : ~0.1s (10-15 chunks typiques)
- **Delta write** : ~0.01s
- **Total** : **< 0.5s** pour un PDF typique

## Consolidation

Pour fusionner le delta dans l'index principal et libérer de l'espace :

```bash
./target/release/lemantiq consolidate index.lemantiq
```

### Ce qui se passe

1. Charge `index.lemantiq` en mémoire
2. Lit et fusionne tous les segments de `index.lemantiq.delta`
3. Sauvegarde le nouvel index consolidé
4. Supprime le fichier `.delta`

### Quand consolider ?

- **Après plusieurs insertions** : Si vous avez ajouté 100+ documents
- **Avant un déploiement** : Pour avoir un seul fichier propre
- **Pour libérer l'espace** : Le delta est append-only, la consolidation optimise

### Performance

- Temps : ~2-5s pour 10k vecteurs
- Pas de perte de données
- Opération atomique (l'ancien index reste intact jusqu'à la fin)

## Suppression (Soft-Delete)

### Comment ça marche

La suppression utilise une stratégie **Soft-Delete** pour garantir des performances instantanées :

1. **Marquage** : Le document est marqué comme supprimé dans le fichier `.delta`
2. **Filtrage** : Les recherches filtrent automatiquement les documents supprimés
3. **Nettoyage** : `lemantiq consolidate` supprime définitivement les documents marqués

### Avantages

- **Instantané** : < 0.01s pour marquer un document comme supprimé
- **Réversible** : Avant consolidation, vous pouvez reconstruire l'index sans le delta
- **Pas de rebuild HNSW** : Le graphe de recherche n'est pas touché jusqu'à la consolidation

### Performance

- **Delete** : ~0.01s (écriture dans le delta)
- **Search** : Pas d'impact (filtrage en mémoire)
- **Consolidate** : ~2-5s pour 10k vecteurs (reconstruction complète)

## Limitations Actuelles

1. Le delta n'est pas encore intégré au graphe HNSW persistant (car `hnsw_rs 0.3.3` ne supporte pas facilement la sérialisation)
2. Le HNSW est reconstruit à chaque chargement (acceptable car très rapide : ~2s pour 10k vecteurs)
3. Pas de gestion de lock (à ajouter pour éviter les écritures concurrentes)

## Prochaines Étapes

- [ ] Ajouter `lemantiq consolidate` pour fusionner le delta
- [ ] Implémenter un système de lock (`.lemantiq.lock`)
- [ ] Optimiser le chargement du delta (mmap?)
- [ ] Supporter d'autres formats (DOCX, TXT, etc.)
