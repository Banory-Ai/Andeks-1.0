import { useState, useCallback, useEffect } from 'react'
import { motion } from 'framer-motion'
import { Search, Settings2, Sparkles, X } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { useAppStore } from '@/stores/appStore'
import type { SearchOptions } from '@/types'

interface SearchBarProps {
  onSearch: (query: string, options: SearchOptions) => void
  loading?: boolean
}

export function SearchBar({ onSearch, loading }: SearchBarProps) {
  const { config } = useAppStore()
  const [query, setQuery] = useState('')
  const [options, setOptions] = useState<SearchOptions>({
    hybrid: config.hybrid_default,
    precise: false,
    k: config.default_k,
  })
  const [showOptions, setShowOptions] = useState(false)

  const handleSubmit = useCallback((e: React.FormEvent) => {
    e.preventDefault()
    if (query.trim()) {
      onSearch(query.trim(), options)
    }
  }, [query, options, onSearch])

  // Keyboard shortcut: Ctrl+K to focus
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault()
        document.getElementById('search-input')?.focus()
      }
    }
    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [])

  return (
    <div className="w-full max-w-3xl mx-auto space-y-4">
      <motion.form 
        onSubmit={handleSubmit}
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        className="relative"
      >
        <GlassPanel variant="elevated" className="flex items-center gap-3 p-2">
          <Search className="w-5 h-5 text-muted ml-3" />
          <input
            id="search-input"
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Rechercher dans vos documents... (Ctrl+K)"
            className="flex-1 bg-transparent border-0 outline-none text-foreground 
                       placeholder:text-muted-subtle text-base tracking-tight"
            disabled={loading}
          />
          {query && (
            <button
              type="button"
              onClick={() => setQuery('')}
              className="p-1 rounded-lg hover:bg-glass text-muted"
            >
              <X className="w-4 h-4" />
            </button>
          )}
          <Button 
            type="submit" 
            disabled={loading || !query.trim()}
            className="glow-accent"
          >
            {loading ? (
              <motion.div
                animate={{ rotate: 360 }}
                transition={{ duration: 1, repeat: Infinity, ease: 'linear' }}
              >
                <Sparkles className="w-4 h-4" />
              </motion.div>
            ) : (
              'Rechercher'
            )}
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon"
            onClick={() => setShowOptions(!showOptions)}
            className={showOptions ? 'text-accent' : ''}
          >
            <Settings2 className="w-4 h-4" />
          </Button>
        </GlassPanel>
      </motion.form>

      {showOptions && (
        <motion.div
          initial={{ opacity: 0, height: 0 }}
          animate={{ opacity: 1, height: 'auto' }}
          exit={{ opacity: 0, height: 0 }}
        >
          <GlassPanel variant="default" className="p-4 space-y-4">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-3">
                <Sparkles className="w-4 h-4 text-accent" />
                <span className="text-sm text-foreground tracking-tight">
                  Recherche hybride
                </span>
              </div>
              <button
                onClick={() => setOptions(prev => ({ ...prev, hybrid: !prev.hybrid }))}
                className={`
                  relative inline-flex h-6 w-11 items-center rounded-full transition-colors
                  ${options.hybrid ? 'bg-accent' : 'bg-glass-elevated'}
                `}
              >
                <span
                  className={`
                    inline-block h-4 w-4 transform rounded-full bg-white transition-transform
                    ${options.hybrid ? 'translate-x-6' : 'translate-x-1'}
                  `}
                />
              </button>
            </div>
            
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-3">
                <span className="text-sm text-foreground tracking-tight">
                  Mode précis
                </span>
              </div>
              <button
                onClick={() => setOptions(prev => ({ ...prev, precise: !prev.precise }))}
                className={`
                  relative inline-flex h-6 w-11 items-center rounded-full transition-colors
                  ${options.precise ? 'bg-accent' : 'bg-glass-elevated'}
                `}
              >
                <span
                  className={`
                    inline-block h-4 w-4 transform rounded-full bg-white transition-transform
                    ${options.precise ? 'translate-x-6' : 'translate-x-1'}
                  `}
                />
              </button>
            </div>
            
            <div className="space-y-2">
              <div className="flex justify-between text-sm">
                <span className="text-muted">Nombre de résultats</span>
                <span className="text-foreground">{options.k}</span>
              </div>
              <input
                type="range"
                value={options.k}
                onChange={(e) => setOptions(prev => ({ ...prev, k: parseInt(e.target.value) }))}
                min={5}
                max={50}
                step={5}
                className="w-full h-2 bg-glass-elevated rounded-lg appearance-none cursor-pointer accent-accent"
              />
            </div>
          </GlassPanel>
        </motion.div>
      )}
    </div>
  )
}
