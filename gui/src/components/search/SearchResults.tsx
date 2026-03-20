import { motion } from 'framer-motion'
import { FileSearch, ArrowUp, ArrowDown } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { ResultCard } from './ResultCard'
import type { SearchResult } from '@/types'

interface SearchResultsProps {
  results: SearchResult[]
  query: string
  loading?: boolean
  totalCount?: number
}

export function SearchResults({ results, query, loading, totalCount }: SearchResultsProps) {
  if (loading) {
    return (
      <div className="space-y-4">
        {[...Array(5)].map((_, i) => (
          <GlassPanel key={i} variant="default" className="p-6">
            <div className="flex items-start gap-4 animate-pulse">
              <div className="w-12 h-12 rounded-xl bg-glass-elevated" />
              <div className="flex-1 space-y-3">
                <div className="h-4 bg-glass-elevated rounded w-1/3" />
                <div className="h-3 bg-glass-elevated rounded w-full" />
                <div className="h-3 bg-glass-elevated rounded w-2/3" />
              </div>
            </div>
          </GlassPanel>
        ))}
      </div>
    )
  }

  if (results.length === 0 && query) {
    return (
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        className="flex flex-col items-center justify-center py-20"
      >
        <GlassPanel variant="elevated" className="p-12 text-center">
          <FileSearch className="w-16 h-16 text-muted mx-auto mb-4" />
          <h3 className="text-lg font-medium text-foreground mb-2">
            Aucun résultat trouvé
          </h3>
          <p className="text-sm text-muted max-w-md">
            Essayez avec d'autres termes ou vérifiez que vos documents sont bien indexés.
          </p>
        </GlassPanel>
      </motion.div>
    )
  }

  return (
    <div className="space-y-4">
      {totalCount !== undefined && (
        <div className="flex items-center justify-between text-sm text-muted">
          <span>{totalCount.toLocaleString()} résultat{totalCount > 1 ? 's' : ''}</span>
          <div className="flex items-center gap-2">
            <span>Trier par pertinence</span>
            <ArrowDown className="w-4 h-4" />
          </div>
        </div>
      )}
      
      <div className="space-y-3">
        {results.map((result, index) => (
          <ResultCard 
            key={`${result.document}-${index}`}
            result={result}
            index={index}
            query={query}
          />
        ))}
      </div>
    </div>
  )
}
