import { useAppStore } from '@/stores/appStore'
import { Button } from '@/components/ui/Button'
import { Badge } from '@/components/ui/Badge'
import { cn } from '@/lib/utils'
import { 
  FolderOpen, 
  Eye, 
  EyeOff, 
  RefreshCw,
  AlertCircle
} from 'lucide-react'
import { useState } from 'react'
import { motion, AnimatePresence } from 'framer-motion'

export function Header() {
  const { 
    indexPath, 
    indexLoaded, 
    indexStats, 
    watcherStatus,
    setIndexPath,
    setIndexLoaded,
    setIndexStats,
    setWatcherStatus,
    showToast
  } = useAppStore()
  
  const [isLoadingIndex, setIsLoadingIndex] = useState(false)
  const [isTogglingWatcher, setIsTogglingWatcher] = useState(false)

  const handleLoadIndex = async () => {
    const { open } = await import('@tauri-apps/plugin-dialog')
    const { invoke } = await import('@tauri-apps/api/core')
    
    const selected = await open({
      multiple: false,
      filters: [{
        name: 'Andeks Index',
        extensions: ['lemantiq']
      }]
    })
    
    if (selected && typeof selected === 'string') {
      setIsLoadingIndex(true)
      try {
        const info = await invoke<{ document_count: number; chunk_count: number; hnsw_enabled: boolean }>('load_index', { path: selected })
        setIndexPath(selected)
        setIndexLoaded(true)
        setIndexStats({
          ...info,
          index_size_mb: 0,
          pending_deltas: 0,
          deleted_docs: 0
        })
        showToast('Index chargé avec succès', 'success')
      } catch (error) {
        showToast(`Erreur: ${error}`, 'error')
      } finally {
        setIsLoadingIndex(false)
      }
    }
  }

  const handleToggleWatcher = async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    setIsTogglingWatcher(true)
    
    try {
      if (watcherStatus.running) {
        await invoke('stop_watcher')
        setWatcherStatus({ ...watcherStatus, running: false })
        showToast('Watcher arrêté', 'info')
      } else {
        const { config } = useAppStore.getState()
        if (!config.watch_folder) {
          showToast('Aucun dossier de surveillance configuré', 'error')
          return
        }
        await invoke('start_watcher', { folder: config.watch_folder })
        setWatcherStatus({ ...watcherStatus, running: true })
        showToast('Watcher démarré', 'success')
      }
    } catch (error) {
      showToast(`Erreur: ${error}`, 'error')
    } finally {
      setIsTogglingWatcher(false)
    }
  }

  return (
    <header className="h-16 border-b border-border flex items-center justify-between px-6 bg-background/50 backdrop-blur">
      <div className="flex items-center gap-4">
        {!indexLoaded ? (
          <div className="flex items-center gap-2 text-muted">
            <AlertCircle className="w-4 h-4" />
            <span className="text-sm">Aucun index chargé</span>
          </div>
        ) : (
          <div className="flex items-center gap-3">
            <Badge variant="success">Index chargé</Badge>
            <span className="text-sm text-muted font-mono truncate max-w-[300px]">
              {indexPath}
            </span>
            {indexStats && (
              <span className="text-xs text-muted">
                {indexStats.document_count.toLocaleString()} docs • {indexStats.chunk_count.toLocaleString()} chunks
              </span>
            )}
          </div>
        )}
      </div>

      <div className="flex items-center gap-2">
        <Button
          variant="glass"
          size="sm"
          onClick={handleLoadIndex}
          disabled={isLoadingIndex}
        >
          {isLoadingIndex ? (
            <motion.div
              animate={{ rotate: 360 }}
              transition={{ duration: 1, repeat: Infinity, ease: 'linear' }}
            >
              <RefreshCw className="w-4 h-4 mr-2" />
            </motion.div>
          ) : (
            <FolderOpen className="w-4 h-4 mr-2" />
          )}
          {indexLoaded ? 'Changer d\'index' : 'Charger un index'}
        </Button>

        {indexLoaded && (
          <Button
            variant={watcherStatus.running ? 'success' : 'glass'}
            size="sm"
            onClick={handleToggleWatcher}
            disabled={isTogglingWatcher}
          >
            {watcherStatus.running ? (
              <><EyeOff className="w-4 h-4 mr-2" /> Arrêter Watcher</>
            ) : (
              <><Eye className="w-4 h-4 mr-2" /> Démarrer Watcher</>
            )}
          </Button>
        )}
      </div>
    </header>
  )
}
