# ✅ Andeks v3.1.0 - Checklist de Déploiement

**Date** : 2025-12-08  
**Statut** : Production Ready - Validé en conditions réelles

---

## 📋 Pré-Déploiement

### Vérifications Système

- [ ] **Windows 10/11** installé
- [ ] **PowerShell 5.1+** disponible
- [ ] **Rust** installé (`rustup --version`)
- [ ] **Espace disque** : Minimum 1 GB libre
- [ ] **Droits** : Accès en écriture au dossier d'installation

### Compilation

```powershell
cd C:\Users\xxx\Downloads\Andeks-v1
cargo build --release
```

- [ ] Compilation réussie (exit code 0)
- [ ] Binaire créé : `target\release\lemantiq.exe`
- [ ] Taille du binaire : ~15-20 MB
- [ ] Pas d'erreurs (warnings OK)

**Temps attendu** : 1-2 minutes

---

## 🔧 Configuration

### 1. Choisir l'Emplacement de l'Index

**Recommandation** : Emplacement fixe, pas dans Downloads

Exemples :
- ✅ `C:\Andeks\index.lemantiq`
- ✅ `D:\Data\Andeks\index.lemantiq`
- ❌ `C:\Users\xxx\Downloads\...` (temporaire)

- [ ] Emplacement choisi : `_________________________`
- [ ] Dossier parent créé
- [ ] Droits en écriture vérifiés

### 2. Choisir le Dossier à Surveiller

**Votre corpus de documents**

Exemples :
- Documents professionnels
- Base de connaissances
- Archives PDF

- [ ] Dossier choisi : `_________________________`
- [ ] Dossier existe
- [ ] Contient des fichiers supportés (PDF, DOCX, XLSX, TXT)
- [ ] Taille estimée : `_________` fichiers

### 3. Configurer le Watcher

Éditer `watcher-simple.ps1` :

```powershell
$watchFolder = "VOTRE_DOSSIER"           # ← Ligne 6
$indexPath = "VOTRE_INDEX.lemantiq"     # ← Ligne 7
$lemantiqExe = "CHEMIN\lemantiq.exe"    # ← Ligne 8
```

- [ ] Chemins configurés
- [ ] Chemins absolus (pas relatifs)
- [ ] Backslashes corrects (`\` pas `/`)

---

## 🚀 Déploiement

### Étape 1 : Test Initial

```powershell
# Créer l'index initial
.\target\release\lemantiq.exe sync "VOTRE_DOSSIER" "VOTRE_INDEX.lemantiq"
```

**Vérifications** :
- [ ] Commande exécutée sans erreur
- [ ] Fichier `.lemantiq.delta` créé
- [ ] Nombre de chunks > 0
- [ ] Temps raisonnable (< 5 min pour 100 fichiers)

### Étape 2 : Vérifier l'Index

```powershell
.\target\release\lemantiq.exe check "VOTRE_INDEX.lemantiq"
```

**Attendu** : `X documents, Y chunks`

- [ ] Index valide
- [ ] Nombre de documents correct
- [ ] Pas d'erreur de corruption

### Étape 3 : Test de Recherche

```powershell
.\target\release\lemantiq.exe search "test" "VOTRE_INDEX.lemantiq" --hybrid
```

- [ ] Résultats retournés
- [ ] Temps de recherche < 1 seconde
- [ ] Résultats pertinents

### Étape 4 : Lancer le Watcher

```powershell
powershell.exe -ExecutionPolicy Bypass -File watcher-simple.ps1
```

**Vérifications** :
- [ ] Watcher démarré sans erreur
- [ ] Message "[OK] Watcher actif" affiché
- [ ] Dossier surveillé correct
- [ ] Index path correct

### Étape 5 : Test de Détection

**Créer un fichier test** :
```powershell
echo "Test" > "VOTRE_DOSSIER\test-andeks.txt"
```

- [ ] Message `[+] Créé: test-andeks.txt` affiché
- [ ] Délai < 1 seconde

**Supprimer le fichier test** :
```powershell
Remove-Item "VOTRE_DOSSIER\test-andeks.txt"
```

- [ ] Message `[-] Supprimé: test-andeks.txt` affiché
- [ ] Délai < 1 seconde

---

## 📊 Validation

### Performance

- [ ] Détection création : < 1s
- [ ] Détection suppression : < 1s
- [ ] Recherche : < 1s
- [ ] Utilisation mémoire : < 50 MB

### Stabilité

Laisser tourner 30 minutes :

- [ ] Aucun crash
- [ ] Mémoire stable
- [ ] Tous les événements détectés

---

## 🔄 Post-Déploiement

### Configuration Automatique (Optionnel)

**Démarrage automatique avec Windows** :

```powershell
# Exécuter en tant qu'administrateur
.\install-watcher-task.ps1
```

- [ ] Tâche planifiée créée
- [ ] Test : Redémarrer Windows
- [ ] Watcher démarre automatiquement

### Consolidation Hebdomadaire (Recommandé)

**Planifier `consolidate-weekly.bat`** :

1. Ouvrir Planificateur de tâches
2. Créer une tâche de base
3. Déclencheur : Hebdomadaire, dimanche 3h
4. Action : `consolidate-weekly.bat`

- [ ] Tâche de consolidation créée
- [ ] Chemin du script correct
- [ ] Test manuel réussi

---

## 📝 Documentation

### Fichiers à Consulter

- [ ] [QUICKSTART.md](QUICKSTART.md) lu
- [ ] [WATCHER_GUIDE.md](WATCHER_GUIDE.md) consulté
- [ ] [README.md](README.md) parcouru

### Formation Utilisateurs

- [ ] Commandes de base documentées
- [ ] Procédure de recherche expliquée
- [ ] Contact support défini

---

## 🐛 Plan de Secours

### En Cas de Problème

**Watcher ne démarre pas** :
```powershell
# Vérifier les chemins
Get-Content watcher-simple.ps1 | Select-String "watchFolder|indexPath|lemantiqExe"
```

**Index corrompu** :
```powershell
# Reconstruire
.\target\release\lemantiq.exe sync "VOTRE_DOSSIER" "VOTRE_INDEX.lemantiq"
```

**Performance lente** :
```powershell
# Consolider
.\target\release\lemantiq.exe consolidate "VOTRE_INDEX.lemantiq"
```

- [ ] Procédures de secours testées
- [ ] Sauvegarde de l'index créée

---

## ✅ Validation Finale

### Checklist Complète

- [ ] ✅ Compilation réussie
- [ ] ✅ Configuration correcte
- [ ] ✅ Index initial créé
- [ ] ✅ Watcher fonctionnel
- [ ] ✅ Détection testée (création + suppression)
- [ ] ✅ Recherche testée
- [ ] ✅ Stabilité validée (30 min+)
- [ ] ✅ Documentation consultée
- [ ] ✅ Plan de secours préparé

### Signatures

**Déployé par** : `_________________________`  
**Date** : `_________________________`  
**Validé par** : `_________________________`  
**Date** : `_________________________`

---

## 📞 Support

### En Cas de Problème

1. **Documentation** : Consulter [WATCHER_GUIDE.md](WATCHER_GUIDE.md) → Dépannage
2. **Tests** : Voir [TEST_REPORT.md](TEST_REPORT.md) → Tests validés
3. **Logs** : Vérifier la fenêtre PowerShell du watcher

### Contacts

- **Documentation** : Voir [DOCS_INDEX.md](DOCS_INDEX.md)
- **Issues** : GitHub (si applicable)

---

## 🎉 Déploiement Réussi !

Si toutes les cases sont cochées, votre installation Andeks est **opérationnelle et prête pour la production**.

**Prochaines étapes** :
1. Minimiser la fenêtre du watcher (ne pas fermer)
2. Utiliser normalement vos documents
3. Consolider l'index chaque semaine
4. Profiter de la recherche sémantique !

---

**Version** : 3.1.0  
**Testé et validé** : 2025-12-08  
**Statut** : Production Ready ✅
