# Andeks Watcher - Guide d'utilisation

## 📋 Vue d'ensemble

Le système de surveillance Andeks permet de maintenir votre index à jour automatiquement en temps réel, sans jamais avoir à reconstruire l'index complet.

## 🎯 Fonctionnalités

- ✅ **Ajout automatique** : Tout nouveau fichier (PDF, DOCX, XLSX, TXT) est indexé instantanément
- ✅ **Modification détectée** : Les fichiers modifiés sont réindexés automatiquement
- ✅ **Suppression propre** : Les fichiers supprimés sont retirés de l'index
- ✅ **Renommage géré** : Les fichiers renommés sont correctement mis à jour
- ✅ **Surveillance récursive** : Tous les sous-dossiers sont surveillés
- ✅ **Multi-format** : PDF, DOCX, XLSX, TXT supportés nativement

## 🚀 Installation rapide (2 minutes)

### Étape 1 : Compiler Lemantiq

```powershell
cd C:\Users\xxx\Downloads\Andeks-v1
cargo build --release
```

### Étape 2 : Configurer le watcher

1. Ouvrez `andeks-watcher.ps1` dans un éditeur de texte
2. Modifiez les 3 lignes de configuration :

```powershell
$watchFolder = "C:\Vos_Documents\Corpus"      # Dossier à surveiller
$indexPath   = "C:\Andeks\index.lemantiq"     # Chemin de votre index
$lemantiqExe = "C:\Andeks\target\release\lemantiq.exe"  # Exécutable
```

### Étape 3 : Lancer le watcher

**Option A : Mode manuel (fenêtre visible)**
- Clic droit sur `andeks-watcher.ps1` → **Exécuter avec PowerShell**
- Minimisez la fenêtre (ne la fermez pas)

**Option B : Mode automatique (arrière-plan)**
- Clic droit sur `install-watcher-task.ps1` → **Exécuter en tant qu'administrateur**
- Le watcher démarrera automatiquement à chaque connexion Windows

## 📊 Utilisation

Une fois le watcher actif :

1. **Ajoutez un fichier** dans le dossier surveillé → Indexé en < 1 seconde
2. **Modifiez un fichier** → Réindexé automatiquement
3. **Supprimez un fichier** → Retiré de l'index
4. **Renommez un fichier** → Mis à jour dans l'index

Aucune action manuelle requise !

## 🔧 Maintenance

### Consolidation hebdomadaire (recommandé)

La consolidation optimise l'index en appliquant définitivement les suppressions.

**Option 1 : Manuel**
```powershell
.\target\release\lemantiq.exe consolidate index.lemantiq
```

**Option 2 : Automatique (tâche planifiée)**

1. Ouvrez le **Planificateur de tâches** Windows
2. Créer une tâche de base :
   - Nom : "Andeks Consolidation"
   - Déclencheur : Hebdomadaire, dimanche 3h00
   - Action : Démarrer un programme
   - Programme : `C:\Users\xxx\Downloads\Andeks-v1\consolidate-weekly.bat`

Ou utilisez le script fourni :
```powershell
# Planifier la consolidation tous les dimanches à 3h
$action = New-ScheduledTaskAction -Execute "C:\Users\xxx\Downloads\Andeks-v1\consolidate-weekly.bat"
$trigger = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Sunday -At 3am
Register-ScheduledTask -TaskName "Andeks Consolidation" -Action $action -Trigger $trigger
```

## 📈 Performance

### Temps de traitement typiques

| Opération | Temps moyen |
|-----------|-------------|
| Ajout PDF (10 pages) | < 1 seconde |
| Modification DOCX | < 2 secondes |
| Suppression | < 100 ms |
| Consolidation (10k docs) | 5-10 secondes |

### Optimisations appliquées

- ✅ **Extraction parallèle** : Utilise tous les cœurs CPU (Rayon)
- ✅ **Écriture batchée** : Les deltas sont écrits efficacement
- ✅ **Soft-delete** : Les suppressions sont instantanées
- ✅ **Debouncing** : Évite les doublons lors des modifications

## 🛠️ Gestion du watcher

### Vérifier l'état
```powershell
Get-ScheduledTask -TaskName "Andeks Watcher"
```

### Arrêter temporairement
```powershell
Stop-ScheduledTask -TaskName "Andeks Watcher"
```

### Redémarrer
```powershell
Start-ScheduledTask -TaskName "Andeks Watcher"
```

### Désinstaller
```powershell
Unregister-ScheduledTask -TaskName "Andeks Watcher" -Confirm:$false
```

## 🐛 Dépannage

### Le watcher ne démarre pas

1. Vérifiez que `lemantiq.exe` existe :
   ```powershell
   Test-Path "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe"
   ```

2. Vérifiez les permissions PowerShell :
   ```powershell
   Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
   ```

### Les fichiers ne sont pas indexés

1. Vérifiez que le watcher est actif (fenêtre PowerShell ouverte ou tâche planifiée en cours)
2. Vérifiez que l'extension du fichier est supportée (PDF, DOCX, XLSX, TXT)
3. Consultez les logs dans la fenêtre PowerShell

### L'index grossit trop

Lancez une consolidation :
```powershell
.\target\release\lemantiq.exe consolidate index.lemantiq
```

## 📝 Architecture technique

### Flux de traitement

```
Fichier modifié
    ↓
FileSystemWatcher (PowerShell)
    ↓
lemantiq.exe insert/delete
    ↓
Extraction (PDF/DOCX/XLSX/TXT) [Parallèle]
    ↓
Chunking intelligent
    ↓
Embedding (Multilingual-E5-small)
    ↓
Écriture Delta (.lemantiq.delta)
    ↓
Index mis à jour (soft-delete pour suppressions)
```

### Consolidation

```
Consolidation hebdomadaire
    ↓
Lecture index principal + deltas
    ↓
Application des suppressions (hard delete)
    ↓
Reconstruction BM25
    ↓
Sauvegarde index optimisé
    ↓
Suppression fichier delta
```

## 🎯 Cas d'usage avancés

### Surveiller plusieurs dossiers

Créez plusieurs instances du watcher avec des noms différents :

```powershell
# Watcher 1 : Documents personnels
$watchFolder = "C:\Users\xxx\Documents"
# ... (reste de la config)

# Watcher 2 : Projets professionnels
$watchFolder = "D:\Projets"
# ... (reste de la config)
```

### Filtrer par type de fichier

Modifiez la ligne `$fileFilter` dans le script :

```powershell
# Uniquement les PDF
$fileFilter = "*.pdf"

# PDF et DOCX uniquement
$fileFilter = "*.pdf", "*.docx"
```

### Exclure des sous-dossiers

Ajoutez une condition dans les événements :

```powershell
$onCreated = {
    $path = $Event.SourceEventArgs.FullPath
    
    # Exclure le dossier "Archives"
    if ($path -like "*\Archives\*") { return }
    
    # ... (reste du code)
}
```

## 📚 Ressources

- **Documentation Lemantiq** : `README.md`
- **Code source** : `src/index.rs` (logique de synchronisation)
- **CLI** : `src/bin/lemantiq.rs` (commandes insert/delete/consolidate)

## 💡 Conseils

1. **Utilisez la version Release** pour de meilleures performances (`cargo build --release`)
2. **Consolidez régulièrement** (hebdomadaire recommandé) pour optimiser l'index
3. **Surveillez la taille du delta** : Si > 10% de l'index, consolidez
4. **Sauvegardez l'index** avant les consolidations importantes

## ✅ Checklist de déploiement

- [ ] Compiler en mode release (`cargo build --release`)
- [ ] Configurer les chemins dans `andeks-watcher.ps1`
- [ ] Tester manuellement le watcher
- [ ] Installer comme tâche planifiée (optionnel)
- [ ] Planifier la consolidation hebdomadaire
- [ ] Vérifier que les fichiers sont bien indexés
- [ ] Documenter les chemins pour l'équipe

---

**Version** : 1.0  
**Dernière mise à jour** : 2025-12-07  
**Compatibilité** : Windows 10/11, PowerShell 5.1+
