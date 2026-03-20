# Guide de Démarrage Rapide - lemantiq v1.0.0

## 🚀 Installation (5 minutes)

### 1. Prérequis
- **Rust** 1.70+ : [rustup.rs](https://rustup.rs/)
- **Python** 3.8+ : [python.org](https://www.python.org/)
- **Git** : [git-scm.com](https://git-scm.com/)

### 2. Cloner et compiler
```bash
git clone https://github.com/lemantiq/lemantiq.git
cd lemantiq-v1.0.0

# Télécharger le modèle multilingue
huggingface-cli download sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2 \
  --local-dir onnx/multilingual --include "onnx/*" "tokenizer.json"

# Compiler (optimisé)
cargo build --release
```

### 3. Installer PyMuPDF (extraction PDF)
```bash
pip install pymupdf
```

---

## 📚 Workflow Complet : De vos PDFs à la Recherche

### Étape 1 : Préparer vos documents
Placez vos fichiers PDF dans un dossier :
```
mes_documents/
├── rapport_2024.pdf
├── guide_utilisateur.pdf
└── notes_reunion.pdf
```

### Étape 2 : Extraire le texte (Smart Mode)
```bash
# Méthode recommandée (Rapide et propre)
python tools\extract_smart.py mes_documents pdf-segments.jsonl
```

**Note** : Le script va scanner le dossier `mes_documents` et créer le fichier `pdf-segments.jsonl` directement en UTF-8.

**Sortie attendue :**
```
📁 Dossier : C:\...\mes_documents
📁 PDF trouvés : 3
⏳ Traitement : rapport_2024.pdf
✅ rapport_2024.pdf
⏳ Traitement : guide_utilisateur.pdf
✅ guide_utilisateur.pdf
⏳ Traitement : notes_reunion.pdf
✅ notes_reunion.pdf
```

Le fichier `pdf-segments.jsonl` contient maintenant tous les segments de texte extraits.

### Étape 3 : Construire l'index lemantiq
```bash
./target/release/lemantiq build-json pdf-segments.jsonl index.lemantiq
```

**Sortie attendue :**
```
📁 JSONL path : pdf-segments.jsonl
📁 Lignes lues : 127
✅ Index built: 127 documents, 127 chunks
ℹ️  HNSW index will be built on-demand during search for optimal performance
```

### Étape 4 : Rechercher dans vos documents
```bash
# Recherche simple
./target/release/lemantiq search "budget 2024" index.lemantiq --k=5

# Recherche précise (plus lente mais plus exacte)
./target/release/lemantiq search "budget 2024" index.lemantiq --k=5 --precise
```

**Sortie attendue :**
```
🚀 Building HNSW index for 127 vectors...  # (si > 1000 vecteurs)
Search done in 45.234 ms

1. 0.892 – rapport_2024.pdf
   Le budget prévisionnel pour l'année 2024 s'élève à 2,5 millions d'euros...

2. 0.847 – notes_reunion.pdf
   Discussion sur l'allocation budgétaire 2024. Décision de reporter...

3. 0.823 – rapport_2024.pdf
   Tableau récapitulatif des dépenses prévisionnelles 2024...
```

---

## 🔍 Commandes Utiles

### Vérifier l'intégrité de l'index
```bash
./target/release/lemantiq check index.lemantiq
```

### Exporter tous les chunks d'un fichier
```bash
./target/release/lemantiq export-file "rapport_2024" index.lemantiq --output export.csv
```

### Recherche multilingue
```bash
# En français
./target/release/lemantiq search "Comment fonctionne le système ?" index.lemantiq

# En anglais
./target/release/lemantiq search "How does the system work?" index.lemantiq

# En espagnol
./target/release/lemantiq search "¿Cómo funciona el sistema?" index.lemantiq
```

---

## ⚡ Optimisation des Performances

### Pour de petits volumes (< 1000 documents)
- Recherche brute-force ultra-rapide (~50μs)
- Pas de construction HNSW nécessaire

### Pour de grands volumes (> 1000 documents)
- **Première recherche** : ~1-2 secondes (construction HNSW)
- **Recherches suivantes** : ~5-20ms (10-100x plus rapide)
- L'index HNSW est conservé en mémoire pendant l'exécution

### Conseils
1. **Groupez vos recherches** : Lancez plusieurs requêtes dans la même session pour profiter du cache HNSW
2. **Utilisez `--precise`** uniquement si nécessaire (plus lent mais plus exact)
3. **Ajustez `--k`** selon vos besoins (par défaut : 5 résultats)

---

## 🛠️ Dépannage

### Erreur : "Le fichier spécifié est introuvable"
**Cause** : Le fichier `pdf-segments.jsonl` n'existe pas.

**Solution** :
```bash
# Vérifiez que le fichier existe
dir pdf-segments.jsonl

# Si absent, relancez l'extraction
python tools\extract_smart.py mes_documents pdf-segments.jsonl
```

### Index vide (0 documents, 0 chunks)
**Cause** : Problème d'encodage du fichier JSONL (souvent UTF-16 sur Windows).

**Solution** :
```bash
# Convertir le fichier en UTF-8
Get-Content pdf-segments.jsonl | Set-Content pdf-segments-utf8.jsonl -Encoding UTF8

# Reconstruire l'index avec le fichier UTF-8
./target/release/lemantiq build-json pdf-segments-utf8.jsonl index.lemantiq
```

**Note** : Si vous voyez une erreur sur la première ligne (`expected value at line 1 column 1`), c'est dû au BOM (Byte Order Mark) ajouté par PowerShell. C'est sans gravité, seule la première ligne est ignorée.

### Erreur : "No module named 'fitz'"
**Cause** : PyMuPDF n'est pas installé.

**Solution** :
```bash
pip install pymupdf
```

### L'extraction PDF échoue
**Cause** : PDF corrompu ou protégé.

**Solution** :
- Vérifiez que le PDF s'ouvre correctement
- Essayez de le réenregistrer avec un autre outil
- Consultez les logs d'erreur dans la console

### Performances lentes
**Cause** : Index très volumineux.

**Solution** :
- Attendez la construction HNSW (une seule fois)
- Vérifiez la RAM disponible (minimum 512MB)
- Fermez les autres applications gourmandes

---

## 📊 Formats Supportés

| Format | Extension | Support |
|--------|-----------|---------|
| PDF | `.pdf` | ✅ Complet |
| Word | `.docx`, `.doc` | ✅ Complet |
| HTML | `.html`, `.htm` | ✅ Complet |
| Email | `.eml` | ✅ Complet |
| Texte | `.txt`, `.md` | ✅ Via `index` |

---

## 🎯 Exemples de Cas d'Usage

### 1. Base de connaissances d'entreprise
```bash
python tools\extract_smart.py ./knowledge_base kb.jsonl
./target/release/lemantiq build-json kb.jsonl kb.lemantiq
./target/release/lemantiq search "politique de télétravail" kb.lemantiq
```

### 2. Documentation technique
```bash
python tools\extract_smart.py ./docs docs.jsonl
./target/release/lemantiq build-json docs.jsonl docs.lemantiq
./target/release/lemantiq search "API authentication" docs.lemantiq
```

### 3. Archives de réunions
```bash
python tools\extract_smart.py ./meetings meetings.jsonl
./target/release/lemantiq build-json meetings.jsonl meetings.lemantiq
./target/release/lemantiq search "décisions Q4 2024" meetings.lemantiq
```

---

## 📞 Support

- **Documentation** : Consultez `ARCHITECTURE.md` et `HNSW_IMPLEMENTATION.md`
- **Issues** : [GitHub Issues](https://github.com/lemantiq/lemantiq/issues)
- **Discussions** : [GitHub Discussions](https://github.com/lemantiq/lemantiq/discussions)

---

**Bon indexing ! 🚀**
