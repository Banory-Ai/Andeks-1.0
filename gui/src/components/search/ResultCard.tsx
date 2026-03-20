import { motion } from 'framer-motion'
import { FileText, ExternalLink, Copy, Trash2 } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { Badge } from '@/components/ui/Badge'
import type { SearchResult } from '@/types'
import { getFileIcon, truncate } from '@/lib/utils'
import { useAppStore } from '@/stores/appStore'

interface ResultCardProps {
  result: SearchResult
  index: number
  query: string
}

export function ResultCard({ result, index, query }: ResultCardProps) {
  const { showToast } = useAppStore()
  
  const highlightText = (text: string, terms: string[]) => {
    if (!terms.length) return text
    
    const regex = new RegExp(`(${terms.join('|')})`, 'gi')
    const parts = text.split(regex)
    
    return parts.map((part, i) => 
      regex.test(part) ? (
        <mark key={i} className="bg-accent/30 text-accent rounded px-0.5">
          {part}
        </mark>
      ) : part
    )
  }

  const extractTerms = (query: string): string[] => {
    return query.toLowerCase()
      .split(/\s+/)
      .filter(term => term.length > 2)
  }

  const handleOpen = async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    try {
      await invoke('open_document', { path: result.document })
    } catch (error) {
      showToast(`Erreur: ${error}`, 'error')
    }
  }

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(result.document)
      showToast('Chemin copié', 'success')
    } catch {
      showToast('Erreur lors de la copie', 'error')
    }
  }

  const handleDelete = async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    try {
      await invoke('delete_document', { docPath: result.document })
      showToast('Document supprimé de l\'index', 'success')
    } catch (error) {
      showToast(`Erreur: ${error}`, 'error')
    }
  }

  const filename = result.document.split('\\').pop() || result.document
  const fileIcon = getFileIcon(filename)
  const terms = extractTerms(query)

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ delay: index * 0.05 }}
    >
      <GlassPanel variant="interactive" className="group">
        <div className="flex items-start gap-4">
          <div className="p-3 rounded-xl bg-glass border border-border text-2xl">
            {fileIcon}
          </div>
          
          <div className="flex-1 min-w-0">
            <div className="flex items-center justify-between mb-2">
              <h3 className="text-sm font-medium text-foreground tracking-tight truncate">
                {filename}
              </h3>
              <Badge variant="accent">
                {(result.score * 100).toFixed(1)}%
              </Badge>
            </div>
            
            <p className="text-sm text-muted leading-relaxed line-clamp-3 mb-3">
              {highlightText(result.snippet, terms)}
            </p>
            
            <div className="flex items-center justify-between">
              <span className="text-xs text-muted-subtle font-mono truncate max-w-[60%]">
                {truncate(result.document, 60)}
              </span>
              
              <div className="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                <Button variant="ghost" size="icon-sm" onClick={handleOpen} title="Ouvrir">
                  <ExternalLink className="w-3.5 h-3.5" />
                </Button>
                <Button variant="ghost" size="icon-sm" onClick={handleCopy} title="Copier le chemin">
                  <Copy className="w-3.5 h-3.5" />
                </Button>
                <Button variant="ghost" size="icon-sm" onClick={handleDelete} className="text-error" title="Supprimer">
                  <Trash2 className="w-3.5 h-3.5" />
                </Button>
              </div>
            </div>
          </div>
        </div>
      </GlassPanel>
    </motion.div>
  )
}
