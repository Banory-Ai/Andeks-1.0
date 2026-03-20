import { useEffect } from 'react'
import { MainLayout } from '@/components/layout/MainLayout'
import { useAppStore } from '@/stores/appStore'
import { motion, AnimatePresence } from 'framer-motion'
import { X } from 'lucide-react'
import './styles/globals.css'
import './styles/glassmorphism.css'

function Toast() {
  const { toast, hideToast } = useAppStore()

  return (
    <AnimatePresence>
      {toast?.visible && (
        <motion.div
          initial={{ opacity: 0, y: 50, x: '-50%' }}
          animate={{ opacity: 1, y: 0, x: '-50%' }}
          exit={{ opacity: 0, y: 20, x: '-50%' }}
          className={`
            fixed bottom-6 left-1/2 z-50 px-4 py-3 rounded-xl shadow-lg
            flex items-center gap-3 min-w-[300px]
            ${toast.type === 'success' ? 'bg-success/20 border border-success/30 text-success' : ''}
            ${toast.type === 'error' ? 'bg-error/20 border border-error/30 text-error' : ''}
            ${toast.type === 'info' ? 'bg-accent/20 border border-accent/30 text-accent' : ''}
          `}
        >
          <span className="flex-1 text-sm font-medium">{toast.message}</span>
          <button 
            onClick={hideToast}
            className="p-1 hover:bg-white/10 rounded-lg transition-colors"
          >
            <X className="w-4 h-4" />
          </button>
        </motion.div>
      )}
    </AnimatePresence>
  )
}

function App() {
  const { loadConfig } = useAppStore()

  useEffect(() => {
    loadConfig()
  }, [loadConfig])

  return (
    <div className="h-full w-full bg-black text-foreground">
      <MainLayout />
      <Toast />
    </div>
  )
}

export default App
