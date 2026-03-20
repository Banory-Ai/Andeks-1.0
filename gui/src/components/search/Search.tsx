import { useState, useCallback } from 'react'
import { SearchBar } from './SearchBar'
import { SearchResults } from './SearchResults'
import { useAppStore } from '@/stores/appStore'
import type { SearchResult, SearchOptions } from '@/types'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Database, AlertCircle } from 'lucide-react'
import { motion } from 'framer-motion'

export function Search() {
  const { indexLoaded, showToast } = useAppStore()
  const [results, setResults] = useState<SearchResult[]>([])
  const [loading, setLoading] = useState(false)
  const [lastQuery, setLastQuery] = useState('')

  const handleSearch = useCallback(async (query: string, options: SearchOptions) => {
    if (!indexLoaded) {
      showToast('Veuillez d\'abord charger un index', 'error')
      return
    }

    setLoading(true)
    setLastQuery(query)

    try {
      const { invoke } = await import('@tauri-apps/api/core')
      const searchResults = await invoke<SearchResult[]>('search', {
        query,
        hybrid: options.hybrid,
        precise: options.precise,
        k: options.k,
      })
      setResults(searchResults)
    } catch (error) {
      showToast(`Erreur de recherche: ${error}`, 'error')
    } finally {
      setLoading(false)
    }
  }, [indexLoaded, showToast])

  if (!indexLoaded) {
    return (
      <div className="h-full flex items-center justify-center">
        <motion.div
          initial={{ opacity: 0, scale: 0.95 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ duration: 0.3 }}
        >
          <GlassPanel variant="elevated" className="p-12 text-center max-w-md">
            <div className="w-20 h-20 rounded-2xl bg-gradient-to-br from-accent/20 to-accent-secondary/20 flex items-center justify-center mx-auto mb-6">
              <Database className="w-10 h-10 text-accent" />
            </div>
            <h2 className="text-2xl font-semibold text-foreground mb-3">
              Bienvenue sur Andeks
            </h2>
            <p className="text-muted mb-6">
              Chargez un index pour commencer à rechercher dans vos documents.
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
    <div className="h-full flex flex-col">
      <div className="mb-6">
        <SearchBar onSearch={handleSearch} loading={loading} />
      </div>
      
      <div className="flex-1 overflow-auto">
        {lastQuery || results.length > 0 ? (
          <SearchResults 
            results={results} 
            query={lastQuery}
            loading={loading}
            totalCount={results.length}
          />
        ) : (
          <div className="h-full flex items-center justify-center">
            <GlassPanel variant="default" className="p-8 text-center">
              <p className="text-muted">
                Entrez votre recherche pour trouver des documents
              </p>
            </GlassPanel>
          </div>
        )}
      </div>
    </div>
  )
}
