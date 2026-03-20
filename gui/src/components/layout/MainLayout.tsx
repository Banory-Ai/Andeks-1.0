import { Sidebar } from './Sidebar'
import { Header } from './Header'
import { useAppStore } from '@/stores/appStore'
import { Search } from '@/components/search/Search'
import { Dashboard } from '@/components/dashboard/Dashboard'
import { Documents } from '@/components/documents/Documents'
import { Settings } from '@/components/settings'
import { AnimatePresence, motion } from 'framer-motion'

export function MainLayout() {
  const { currentView } = useAppStore()

  const views = {
    search: Search,
    dashboard: Dashboard,
    documents: Documents,
    settings: Settings,
  }

  const CurrentView = views[currentView]

  return (
    <div className="flex h-full w-full liquid-gradient">
      <Sidebar />
      
      <div className="flex-1 flex flex-col min-w-0">
        <Header />
        
        <main className="flex-1 overflow-auto p-6">
          <AnimatePresence mode="wait">
            <motion.div
              key={currentView}
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -10 }}
              transition={{ duration: 0.2 }}
              className="h-full"
            >
              <CurrentView />
            </motion.div>
          </AnimatePresence>
        </main>
      </div>
    </div>
  )
}
