import { cn } from '@/lib/utils'
import { useAppStore } from '@/stores/appStore'
import type { View } from '@/types'
import { 
  Search, 
  LayoutDashboard, 
  Files, 
  Settings, 
  Eye,
  Database
} from 'lucide-react'
import { motion } from 'framer-motion'

const navItems: { id: View; label: string; icon: typeof Search }[] = [
  { id: 'search', label: 'Recherche', icon: Search },
  { id: 'dashboard', label: 'Dashboard', icon: LayoutDashboard },
  { id: 'documents', label: 'Documents', icon: Files },
  { id: 'settings', label: 'Paramètres', icon: Settings },
]

export function Sidebar() {
  const { currentView, setCurrentView, indexLoaded, watcherStatus } = useAppStore()

  return (
    <aside className="w-64 h-full flex flex-col border-r border-border bg-background">
      {/* Logo */}
      <div className="p-6 border-b border-border">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-accent to-accent-secondary flex items-center justify-center">
            <Database className="w-5 h-5 text-white" />
          </div>
          <div>
            <h1 className="text-lg font-semibold text-foreground tracking-tight">Andeks</h1>
            <p className="text-xs text-muted">Recherche sémantique</p>
          </div>
        </div>
      </div>

      {/* Navigation */}
      <nav className="flex-1 p-4 space-y-1">
        {navItems.map((item) => {
          const isActive = currentView === item.id
          const Icon = item.icon
          
          return (
            <button
              key={item.id}
              onClick={() => setCurrentView(item.id)}
              className={cn(
                'w-full flex items-center gap-3 px-4 py-3 rounded-xl text-left',
                'transition-all duration-200 relative',
                isActive
                  ? 'text-foreground'
                  : 'text-muted hover:bg-glass hover:text-foreground'
              )}
            >
              {isActive && (
                <motion.div
                  layoutId="activeNav"
                  className="absolute inset-0 bg-glass-elevated border border-border rounded-xl"
                  transition={{ type: 'spring', bounce: 0.2, duration: 0.6 }}
                />
              )}
              <span className="relative flex items-center gap-3">
                <Icon className={cn('w-4 h-4', isActive && 'text-accent')} />
                <span className="text-sm font-medium tracking-tight">{item.label}</span>
              </span>
            </button>
          )
        })}
      </nav>

      {/* Status */}
      <div className="p-4 border-t border-border">
        <div className="space-y-3">
          <div className="flex items-center justify-between text-sm">
            <span className="text-muted">Index</span>
            <span className={cn(
              'text-xs font-medium',
              indexLoaded ? 'text-success' : 'text-muted'
            )}>
              {indexLoaded ? 'Chargé' : 'Non chargé'}
            </span>
          </div>
          <div className="flex items-center justify-between text-sm">
            <span className="text-muted">Watcher</span>
            <div className="flex items-center gap-2">
              {watcherStatus.running && (
                <motion.span
                  animate={{ opacity: [1, 0.5, 1] }}
                  transition={{ duration: 2, repeat: Infinity }}
                  className="w-1.5 h-1.5 rounded-full bg-success"
                />
              )}
              <span className={cn(
                'text-xs font-medium',
                watcherStatus.running ? 'text-success' : 'text-muted'
              )}>
                {watcherStatus.running ? 'Actif' : 'Inactif'}
              </span>
            </div>
          </div>
        </div>
      </div>
    </aside>
  )
}
