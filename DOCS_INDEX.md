# 📚 Andeks - Index de la Documentation

**Version 3.1.0** | Dernière mise à jour : 2025-12-08

---

## 🎯 Par Besoin

### Je veux démarrer rapidement
→ **[QUICKSTART.md](QUICKSTART.md)** (5 minutes)

### Je veux tout comprendre
→ **[README.md](README.md)** (documentation complète)

### Je veux configurer le watcher
→ **[WATCHER_GUIDE.md](WATCHER_GUIDE.md)** (guide détaillé)

### Je veux voir les tests
→ **[TEST_REPORT.md](TEST_REPORT.md)** (rapport de validation)

### Je veux connaître les changements
→ **[CHANGELOG.md](CHANGELOG.md)** (historique des versions)

### Je veux mapper les fonctionnalités
→ **[FEATURE_MAPPING.md](FEATURE_MAPPING.md)** (mapping complet)

---

## 📖 Documentation par Fichier

### [README.md](README.md)
**Documentation principale** - Tout ce qu'il faut savoir sur Andeks

**Contenu** :
- Vue d'ensemble du projet
- Installation et prérequis
- Guide d'utilisation (CLI + GUI)
- Architecture technique
- Benchmarks de performance
- Dépannage
- Roadmap

**Pour qui** : Tous les utilisateurs

---

### [QUICKSTART.md](QUICKSTART.md)
**Guide de démarrage rapide** - Être opérationnel en 5 minutes

**Contenu** :
- Installation en 2 étapes
- Configuration minimale du watcher
- Commandes essentielles
- Astuces pratiques

**Pour qui** : Nouveaux utilisateurs pressés

---

### [WATCHER_GUIDE.md](WATCHER_GUIDE.md)
**Guide complet du watcher** - Tout sur la surveillance automatique

**Contenu** :
- Installation pas à pas
- Configuration détaillée
- Utilisation quotidienne
- Maintenance et consolidation
- Dépannage
- Cas d'usage avancés
- Architecture technique du watcher

**Pour qui** : Utilisateurs du système de surveillance

---

### [TEST_REPORT.md](TEST_REPORT.md)
**Rapport de tests** - Validation en conditions réelles

**Contenu** :
- 7 tests validés
- Métriques de performance mesurées
- Test de stabilité (1h37m+)
- Corpus de test réel
- Comparaison avant/après
- Recommandations de déploiement

**Pour qui** : Responsables techniques, DevOps

---

### [CHANGELOG.md](CHANGELOG.md)
**Historique des versions** - Tous les changements documentés

**Contenu** :
- Version 3.1.0 (actuelle)
  - Nouvelles fonctionnalités
  - Optimisations
  - Corrections de bugs
  - Tests validés
- Versions précédentes (3.0.0, 2.0.0, 1.0.0)

**Pour qui** : Développeurs, mainteneurs

---

### [FEATURE_MAPPING.md](FEATURE_MAPPING.md)
**Mapping des fonctionnalités** - Correspondance Lemantiq ↔ Andeks GUI

**Contenu** :
- Fonctionnalités du moteur Lemantiq
- Implémentation dans la GUI
- Statut (implémenté/manquant)
- Commandes CLI correspondantes

**Pour qui** : Développeurs, contributeurs

---

## 🛠️ Scripts et Outils

### Scripts PowerShell

| Fichier | Description | Usage |
|---------|-------------|-------|
| `watcher-simple.ps1` | Watcher minimaliste ✅ | Production (recommandé) |
| `andeks-watcher.ps1` | Watcher complet | Production (avancé) |
| `start-watcher.ps1` | Assistant configuration | Premier démarrage |
| `install-watcher-task.ps1` | Installation service | Démarrage automatique |
| `test-watcher-simple.ps1` | Test basique | Validation |
| `test-watcher-complete.ps1` | Test complet | Validation avancée |

### Scripts Batch

| Fichier | Description | Usage |
|---------|-------------|-------|
| `consolidate-weekly.bat` | Consolidation auto | Planification hebdo |

---

## 🗂️ Structure du Projet

```
Andeks-v1/
├── 📚 Documentation
│   ├── README.md              ← Documentation principale
│   ├── QUICKSTART.md          ← Démarrage rapide
│   ├── WATCHER_GUIDE.md       ← Guide du watcher
│   ├── TEST_REPORT.md         ← Rapport de tests
│   ├── CHANGELOG.md           ← Historique
│   ├── FEATURE_MAPPING.md     ← Mapping fonctionnalités
│   └── DOCS_INDEX.md          ← Ce fichier
│
├── 🔧 Scripts de Production
│   ├── watcher-simple.ps1     ← Watcher (recommandé)
│   ├── andeks-watcher.ps1     ← Watcher complet
│   ├── start-watcher.ps1      ← Assistant config
│   ├── install-watcher-task.ps1 ← Service Windows
│   └── consolidate-weekly.bat ← Consolidation auto
│
├── 🧪 Scripts de Test
│   ├── test-watcher-simple.ps1
│   ├── test-watcher-complete.ps1
│   └── quick-start.ps1
│
├── 💻 Code Source
│   ├── src/                   ← Bibliothèque Rust
│   │   ├── lib.rs
│   │   ├── index.rs
│   │   ├── search.rs
│   │   ├── embed.rs
│   │   └── bin/
│   │       └── lemantiq.rs    ← CLI
│   └── gui/                   ← Interface Tauri
│       ├── src-tauri/         ← Backend
│       └── src/               ← Frontend
│
└── 🎯 Exécutables
    └── target/release/
        └── lemantiq.exe       ← Binaire principal
```

---

## 🎓 Parcours d'Apprentissage

### Niveau 1 : Débutant
1. Lire [QUICKSTART.md](QUICKSTART.md)
2. Compiler le projet
3. Lancer `watcher-simple.ps1`
4. Tester avec quelques fichiers

### Niveau 2 : Utilisateur
1. Lire [README.md](README.md) → Section "Utilisation"
2. Lire [WATCHER_GUIDE.md](WATCHER_GUIDE.md)
3. Configurer le watcher pour vos besoins
4. Planifier la consolidation hebdomadaire

### Niveau 3 : Avancé
1. Lire [README.md](README.md) → Section "Architecture"
2. Lire [TEST_REPORT.md](TEST_REPORT.md)
3. Consulter [FEATURE_MAPPING.md](FEATURE_MAPPING.md)
4. Explorer le code source

### Niveau 4 : Développeur
1. Lire [CHANGELOG.md](CHANGELOG.md)
2. Étudier `src/index.rs` et `src/search.rs`
3. Comprendre l'architecture Tauri
4. Contribuer au projet

---

## 🔍 Recherche Rapide

### Par Mot-Clé

- **Installation** → [QUICKSTART.md](QUICKSTART.md) ou [README.md](README.md)
- **Watcher** → [WATCHER_GUIDE.md](WATCHER_GUIDE.md)
- **Performance** → [TEST_REPORT.md](TEST_REPORT.md)
- **Bugs** → [CHANGELOG.md](CHANGELOG.md) → Section "Corrigé"
- **CLI** → [README.md](README.md) → Section "CLI"
- **GUI** → [README.md](README.md) → Section "GUI"
- **Tests** → [TEST_REPORT.md](TEST_REPORT.md)
- **Dépannage** → [README.md](README.md) ou [WATCHER_GUIDE.md](WATCHER_GUIDE.md)

---

## 📊 Métriques de Documentation

| Métrique | Valeur |
|----------|--------|
| Fichiers de documentation | 6 |
| Pages totales | ~50 |
| Scripts fournis | 9 |
| Tests documentés | 7 |
| Exemples de code | 30+ |
| Captures d'écran | 0 (CLI uniquement) |

---

## 🆕 Dernières Mises à Jour

**2025-12-08 18:15** :
- ✅ README.md mis à jour avec v3.1.0
- ✅ TEST_REPORT.md complété avec test de stabilité
- ✅ CHANGELOG.md créé
- ✅ QUICKSTART.md ajouté
- ✅ DOCS_INDEX.md créé (ce fichier)

---

## 💡 Conseils de Lecture

1. **Première fois** : Commencez par [QUICKSTART.md](QUICKSTART.md)
2. **Problème** : Consultez la section Dépannage de [README.md](README.md)
3. **Curiosité** : Explorez [TEST_REPORT.md](TEST_REPORT.md)
4. **Contribution** : Lisez [CHANGELOG.md](CHANGELOG.md) et [FEATURE_MAPPING.md](FEATURE_MAPPING.md)

---

**Bonne lecture !** 📖

Si vous ne trouvez pas ce que vous cherchez, consultez [README.md](README.md) qui contient la documentation la plus complète.
