import { motion } from 'framer-motion'
import { Files, Layers, HardDrive, Zap, Activity, Database } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import type { IndexStats } from '@/types'

interface StatsGridProps {
  stats: IndexStats
}

const container = {
  hidden: { opacity: 0 },
  show: {
    opacity: 1,
    transition: { staggerChildren: 0.1 }
  }
}

const item = {
  hidden: { opacity: 0, y: 20 },
  show: { opacity: 1, y: 0 }
}

export function StatsGrid({ stats }: StatsGridProps) {
  const cards = [
    {
      icon: Files,
      label: 'Documents',
      value: stats.totalDocuments.toLocaleString(),
      color: 'text-blue-400',
      bg: 'bg-blue-500/10',
    },
    {
      icon: Layers,
      label: 'Chunks',
      value: stats.totalChunks.toLocaleString(),
      color: 'text-violet-400',
      bg: 'bg-violet-500/10',
    },
    {
      icon: HardDrive,
      label: 'Taille index',
      value: `${stats.index_size_mb.toFixed(1)} MB`,
      color: 'text-emerald-400',
      bg: 'bg-emerald-500/10',
    },
    {
      icon: Zap,
      label: 'Recherche',
      value: stats.hnswEnabled ? '<5ms' : '<50ms',
      color: 'text-amber-400',
      bg: 'bg-amber-500/10',
      badge: stats.hnswEnabled ? 'HNSW' : 'Scan',
    },
  ]

  return (
    <motion.div 
      variants={container}
      initial="hidden"
      animate="show"
      className="grid grid-cols-2 lg:grid-cols-4 gap-4"
    >
      {cards.map((card) => (
        <motion.div key={card.label} variants={item}>
          <GlassPanel variant="elevated" className="p-5">
            <div className="flex items-start justify-between mb-4">
              <div className={`p-2.5 rounded-xl ${card.bg}`}>
                <card.icon className={`w-5 h-5 ${card.color}`} />
              </div>
              {card.badge && (
                <span className="text-xs font-medium text-muted bg-glass px-2 py-1 rounded-full">
                  {card.badge}
                </span>
              )}
            </div>
            <div className="space-y-1">
              <p className="text-2xl font-semibold text-foreground tracking-tighter">
                {card.value}
              </p>
              <p className="text-sm text-muted">{card.label}</p>
            </div>
          </GlassPanel>
        </motion.div>
      ))}
    </motion.div>
  )
}
