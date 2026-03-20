import { useAppStore } from '@/stores/appStore'
import { StatsGrid } from './StatsGrid'
import { IndexHealth } from './IndexHealth'
import { WatcherPanel } from './WatcherPanel'
import { ActivityChart } from './ActivityChart'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Database, AlertCircle } from 'lucide-react'
import { motion } from 'framer-motion'

export function Dashboard() {
  const { indexLoaded, indexStats } = useAppStore()

  if (!indexLoaded) {
    return (
      <div className="h-full flex items-center justify-center">
        <motion.div
          initial={{ opacity: 0, scale: 0.95 }}
          animate={{ opacity: 1, scale: 1 }}
        >
          <GlassPanel variant="elevated" className="p-12 text-center max-w-md">
            <div className="w-20 h-20 rounded-2xl bg-glass flex items-center justify-center mx-auto mb-6">
              <Database className="w-10 h-10 text-muted" />
            </div>
            <h2 className="text-2xl font-semibold text-foreground mb-3">
              Dashboard
            </h2>
            <p className="text-muted mb-6">
              Chargez un index pour voir les statistiques et la santé de votre base de documents.
            </p>
            <div className="flex items-center gap-2 text-sm text-warning bg-warning/10 rounded-lg p-3">
              <AlertCircle className="w-4 h-4" />
              <span>Aucun index chargé</span>
            </div>
          </GlassPanel>
        </motion.div>
      </div>
    )
  }

  return (
    <div className="space-y-6">
      {indexStats && <StatsGrid stats={indexStats} />}
      
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <IndexHealth />
        <WatcherPanel />
      </div>
      
      <ActivityChart />
    </div>
  )
}
