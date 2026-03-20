import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { Badge } from '@/components/ui/Badge'
import { CheckCircle, AlertTriangle, RefreshCw, Trash2 } from 'lucide-react'
import { useAppStore } from '@/stores/appStore'
import { useState } from 'react'
import { motion } from 'framer-motion'

export function IndexHealth() {
  const { indexStats, refreshStats, showToast } = useAppStore()
  const [isConsolidating, setIsConsolidating] = useState(false)

  const handleConsolidate = async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    setIsConsolidating(true)
    try {
      await invoke('consolidate_index')
      showToast('Index consolidé avec succès', 'success')
      await refreshStats()
    } catch (error) {
      showToast(`Erreur: ${error}`, 'error')
    } finally {
      setIsConsolidating(false)
    }
  }

  if (!indexStats) return null

  const hasDeltas = indexStats.pending_deltas > 0
  const hasDeleted = indexStats.deleted_docs > 0
  const needsConsolidation = hasDeltas || hasDeleted

  return (
    <GlassPanel variant="elevated" className="p-6">
      <div className="flex items-center justify-between mb-6">
        <div>
          <h3 className="text-lg font-medium text-foreground tracking-tight">
            Santé de l'index
          </h3>
          <p className="text-sm text-muted">
            État et maintenance de l'index
          </p>
        </div>
        {needsConsolidation ? (
          <Badge variant="warning">Maintenance recommandée</Badge>
        ) : (
          <Badge variant="success">Index optimal</Badge>
        )}
      </div>

      <div className="space-y-4 mb-6">
        <div className="flex items-center justify-between py-3 border-b border-border">
          <div className="flex items-center gap-3">
            {hasDeltas ? (
              <AlertTriangle className="w-5 h-5 text-warning" />
            ) : (
              <CheckCircle className="w-5 h-5 text-success" />
            )}
            <span className="text-sm text-foreground">Deltas en attente</span>
          </div>
          <span className="text-sm font-medium">{indexStats.pending_deltas}</span>
        </div>

        <div className="flex items-center justify-between py-3 border-b border-border">
          <div className="flex items-center gap-3">
            {hasDeleted ? (
              <AlertTriangle className="w-5 h-5 text-warning" />
            ) : (
              <CheckCircle className="w-5 h-5 text-success" />
            )}
            <span className="text-sm text-foreground">Documents supprimés (soft)</span>
          </div>
          <span className="text-sm font-medium">{indexStats.deleted_docs}</span>
        </div>

        <div className="flex items-center justify-between py-3">
          <div className="flex items-center gap-3">
            <CheckCircle className="w-5 h-5 text-success" />
            <span className="text-sm text-foreground">Index HNSW</span>
          </div>
          <Badge variant={indexStats.hnswEnabled ? 'success' : 'default'}>
            {indexStats.hnswEnabled ? 'Actif' : 'Inactif'}
          </Badge>
        </div>
      </div>

      <Button
        variant={needsConsolidation ? 'default' : 'secondary'}
        className="w-full"
        onClick={handleConsolidate}
        disabled={isConsolidating}
      >
        {isConsolidating ? (
          <motion.div
            animate={{ rotate: 360 }}
            transition={{ duration: 1, repeat: Infinity, ease: 'linear' }}
            className="mr-2"
          >
            <RefreshCw className="w-4 h-4" />
          </motion.div>
        ) : (
          <Trash2 className="w-4 h-4 mr-2" />
        )}
        {isConsolidating ? 'Consolidation...' : 'Consolider l\'index'}
      </Button>
    </GlassPanel>
  )
}
