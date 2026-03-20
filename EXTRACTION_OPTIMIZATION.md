# Optimisation de l'extraction PDF

## 🚀 Solution Finale : Mode "Smart" (PyMuPDF + Heuristiques)

Nous avons implémenté une solution hybride qui combine la vitesse brute de PyMuPDF avec l'intelligence de nettoyage de Docling.

### 📊 Résultats (sur 1 076 PDFs)

| Méthode | Temps / PDF | Temps Total | Qualité |
|---------|-------------|-------------|---------|
| **Docling (OCR)** | ~35-40 s | ~11 h | Excellente |
| **Docling (No-OCR)** | ~16 s | ~5 h | Très bonne |
| **Smart Mode** | **~0.15 s** | **~3 min** | **Excellente** |

### ✅ Ce que fait le script `tools/extract_smart.py` :

1.  **Extraction Ultra-Rapide** : Utilise `PyMuPDF` pour lire le texte brut instantanément.
2.  **Préservation de l'Ordre** : Trie les blocs de texte par position (haut-gauche vers bas-droite) pour garder le flux de lecture naturel.
3.  **Nettoyage Intelligent** :
    *   Supprime les en-têtes et pieds de page (numéros de page, "confidential", etc.).
    *   Détecte et supprime les lignes répétitives (titres de documents qui reviennent sur chaque page).
    *   Supprime les lignes trop courtes ou parasites.

### 🛠️ Comment l'utiliser

C'est maintenant la méthode recommandée :

```powershell
# 1. Installer la dépendance
pip install pymupdf

# 2. Lancer l'extraction (prend ~3 minutes pour 1000 PDFs)
python tools\extract_smart.py C:\Chemin\Vers\Vos\PDFs pdf-segments.jsonl
```

### 🔍 Comparaison Technique

*   **Docling** est très puissant pour les tableaux complexes et les scans (OCR), mais il est lourd car il charge des modèles d'IA pour la mise en page.
*   **Smart Mode** est léger et déterministe. Il est parfait pour les PDFs "natifs" (articles scientifiques, rapports numériques) où le texte est déjà présent.

### ⚠️ Limitations

*   Ne fonctionne pas sur les **scans purs** (images sans texte sélectionnable).
*   La structure des tableaux complexes peut être perdue (le texte est extrait ligne par ligne).
