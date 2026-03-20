# 🚀 Andeks - Guide de Démarrage Rapide

**Version 3.1.0** | Prêt pour la production | Testé et validé

---

## ⚡ Installation (2 minutes)

### 1. Compiler

```powershell
cd C:\Users\xxx\Downloads\Andeks-v1
cargo build --release
```

⏱️ Temps : ~2 minutes  
📦 Résultat : `target\release\lemantiq.exe`

### 2. Lancer le Watcher

```powershell
# Éditer watcher-simple.ps1 pour configurer vos chemins
notepad watcher-simple.ps1

# Lancer
powershell.exe -ExecutionPolicy Bypass -File watcher-simple.ps1
```

✅ **C'est tout !** Vos fichiers sont maintenant surveillés en temps réel.

---

## 📁 Configuration du Watcher

Éditez `watcher-simple.ps1` :

```powershell
# LIGNE 6-8 : Modifier ces 3 chemins
$watchFolder = "C:\VosDocs\Corpus"              # ← Votre dossier à surveiller
$indexPath = "C:\Andeks\index.lemantiq"         # ← Où stocker l'index
$lemantiqExe = "C:\Andeks\target\release\lemantiq.exe"  # ← Exécutable
```

---

## 🎯 Utilisation Quotidienne

### Rechercher

```powershell
# Recherche simple
.\target\release\lemantiq.exe search "votre requête" index.lemantiq

# Recherche hybride (recommandé)
.\target\release\lemantiq.exe search "GDPR compliance" index.lemantiq --hybrid -k 10
```

### Vérifier l'Index

```powershell
# Stats rapides
.\target\release\lemantiq.exe check index.lemantiq

# Synchroniser manuellement
.\target\release\lemantiq.exe sync "C:\VosDocs" index.lemantiq
```

### Optimiser (1x/semaine)

```powershell
# Consolider l'index
.\target\release\lemantiq.exe consolidate index.lemantiq
```

---

## 📊 Ce qui Fonctionne (Testé ✅)

| Fonctionnalité | Statut | Performance |
|----------------|--------|-------------|
| Détection création fichier | ✅ | < 100ms |
| Détection suppression | ✅ | < 100ms |
| Indexation parallèle | ✅ | 8x plus rapide |
| Stabilité watcher | ✅ | 1h37m+ testé |
| Formats supportés | ✅ | PDF, DOCX, XLSX, TXT |
| Recherche hybride | ✅ | < 100ms (100k chunks) |

---

## 🔧 Maintenance

### Hebdomadaire (Recommandé)

```powershell
# Consolider l'index (optimise)
.\target\release\lemantiq.exe consolidate index.lemantiq
```

### Si Problème

```powershell
# Vérifier l'intégrité
.\target\release\lemantiq.exe check index.lemantiq

# Reconstruire si nécessaire
.\target\release\lemantiq.exe sync "C:\VosDocs" index.lemantiq
```

---

## 📚 Documentation Complète

- **[README.md](README.md)** : Documentation complète
- **[WATCHER_GUIDE.md](WATCHER_GUIDE.md)** : Guide du watcher
- **[TEST_REPORT.md](TEST_REPORT.md)** : Rapport de tests
- **[CHANGELOG.md](CHANGELOG.md)** : Historique des versions

---

## 💡 Astuces

### Démarrage Automatique

Pour que le watcher démarre avec Windows :

```powershell
# Exécuter en tant qu'administrateur
.\install-watcher-task.ps1
```

### Mode REPL (Interactif)

Pour des recherches répétées :

```powershell
.\target\release\lemantiq.exe repl index.lemantiq --hybrid
```

### GUI (Interface Graphique)

```powershell
cd gui
npm install
npm run tauri dev
```

---

## ⚠️ Important

- **Ne fermez pas** la fenêtre PowerShell du watcher (minimisez-la)
- **Consolidez** l'index une fois par semaine
- **Sauvegardez** votre index avant les consolidations importantes

---

## 🆘 Support

En cas de problème :

1. Consultez [WATCHER_GUIDE.md](WATCHER_GUIDE.md) → Section Dépannage
2. Vérifiez [TEST_REPORT.md](TEST_REPORT.md) → Tests validés
3. Relancez `sync` pour reconstruire l'index

---

**Prêt à l'emploi !** 🎉

Le système a été testé en conditions réelles et est **validé pour la production**.
