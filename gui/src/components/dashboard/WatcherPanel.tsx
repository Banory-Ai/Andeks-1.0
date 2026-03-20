import { motion } from 'framer-motion'
import { Eye, EyeOff, Folder, Play, Square, Activity, FilePlus, FileMinus, RefreshCw } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { Badge } from '@/components/ui/Badge'
import { ScrollArea } from '@radix-ui/react-scroll-area'
import { useAppStore } from '@/stores/appStore'
import { useEffect, useState } from 'react'
import type { WatcherEvent } from '@/types'

export function WatcherPanel() {
  const { 
    watcherStatus, 
    watcherEvents, 
    config,
    setWatcherStatus,
    addWatcherEvent,
    showToast
  } = useAppStore()
  
  const [isToggling, setIsToggling] = useState(false)

  useEffect(() => {
    // Listen for watcher events from backend
    const listenToEvents = async () => {
      const { listen } = await import('@tauri-apps/api/event')
      
      const unlistenCreated = await listen<string>('watcher:file-created', (event) => {
        addWatcherEvent({
          time: new Date().toLocaleTimeString(),
          type: 'created',
          filename: event.payload.split('\\').pop() || event.payload,
          path: event.payload
        })
      })

      const unlistenRemoved = await listen<string>('watcher:file-removed', (event) => {
        addWatcherEvent({
          time: new Date().toLocaleTimeString(),
          type: 'deleted',
          filename: event.payload.split('\\').pop() || event.payload,
          path: event.payload
        })
      })

      return () => {
        unlistenCreated()
        unlistenRemoved()
      }
    }

    listenToEvents()
  }, [addWatcherEvent])

  const handleToggle = async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    setIsToggling(true)
    
    try {
      if (watcherStatus.running) {
        await invoke('stop_watcher')
        setWatcherStatus({ ...watcherStatus, running: false })
        showToast('Watcher arrêté', 'info')
      } else {
        if (!config.watch_folder) {
          showToast('Aucun dossier configuré dans les paramètres', 'error')
          setIsToggling(false)
          return
        }
        await invoke('start_watcher', { folder: config.watch_folder })
        setWatcherStatus({ ...watcherStatus, running: true })
        showToast('Watcher démarré', 'success')
      }
    } catch (error) {
      showToast(`Erreur: ${error}`, 'error')
    } finally {
      setIsToggling(false)
    }
  }

  return (
    <GlassPanel variant="elevated" className="overflow-hidden">
      <div className="p-5 border-b border-border">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className={`p-2 rounded-xl ${watcherStatus.running ? 'bg-emerald-500/10' : 'bg-glass'}`}>
              {watcherStatus.running ? (
                <Eye className="w-5 h-5 text-emerald-400" />
              ) : (
                <EyeOff className="w-5 h-5 text-muted" />
              )}
            </div>
            <div>
              <h3 className="text-sm font-medium text-foreground tracking-tight">
                Watcher {watcherStatus.running ? 'actif' : 'inactif'}
              </h3>
              <p className="text-xs text-muted">
                {config.watch_folder || 'Aucun dossier configuré'}
              </p>
            </div>
          </div>
          
          <Button
            variant={watcherStatus.running ? 'ghost' : 'default'}
            size="sm"
            onClick={handleToggle}
            disabled={isToggling || !config.watch_folder}
            className={watcherStatus.running ? 'text-error' : ''}
          >
            {isToggling ? (
              <motion.div
                animate={{ rotate: 360 }}
                transition={{ duration: 1, repeat: Infinity, ease: 'linear' }}
                className="mr-2"
              >
                <RefreshCw className="w-4 h-4" />
              </motion.div>
            ) : watcherStatus.running ? (
              <><Square className="w-4 h-4 mr-2" /> Arrêter</>
            ) : (
              <><Play className="w-4 h-4 mr-2" /> Démarrer</>
            )}
          </Button>
        </div>
      </div>
      
      <div className="h-48 overflow-auto">
        <div className="p-3 space-y-2">
          {watcherEvents.length === 0 ? (
            <div className="text-center py-8 text-muted text-sm">
              Aucun événement récent
            </div>
          ) : (
            watcherEvents.map((event, i) => (
              <motion.div
                key={i}
                initial={{ opacity: 0, x: -20 }}
                animate={{ opacity: 1, x: 0 }}
                className="flex items-center gap-3 text-sm p-2 rounded-lg bg-glass/50"
              >
                <span className="text-xs text-muted-subtle font-mono">
                  {event.time}
                </span>
                <span className={`
                  ${event.type === 'created' ? 'text-emerald-400' : ''}
                  ${event.type === 'deleted' ? 'text-error' : ''}
                  ${event.type === 'modified' ? 'text-amber-400' : ''}
                `}>
                  {event.type === 'created' && <FilePlus className="w-4 h-4" />}
                  {event.type === 'deleted' && <FileMinus className="w-4 h-4" />}
                  {event.type === 'modified' && <RefreshCw className="w-4 h-4" />}
                </span>
                <span className="text-muted truncate">{event.filename}</span>
              </motion.div>
            ))
          )}
        </div>
      </div>
    </GlassPanel>
  )
}
