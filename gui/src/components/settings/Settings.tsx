import { useState } from 'react'
import { motion } from 'framer-motion'
import { Folder, Database, SettingsIcon, Bell, Shield } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { useAppStore } from '@/stores/appStore'

const tabs = [
  { id: 'general', label: 'Général', icon: SettingsIcon },
  { id: 'paths', label: 'Chemins', icon: Folder },
  { id: 'performance', label: 'Performance', icon: Database },
]

export function SettingsPage() {
  const [activeTab, setActiveTab] = useState('general')

  return (
    <div className="h-full flex gap-6">
      {/* Sidebar */}
      <div className="w-64 space-y-2">
        {tabs.map((tab) => (
          <button
            key={tab.id}
            onClick={() => setActiveTab(tab.id)}
            className={`w-full flex items-center gap-3 px-4 py-3 rounded-xl text-left
                       transition-all duration-200 ${
              activeTab === tab.id
                ? 'bg-glass-elevated border border-border text-foreground'
                : 'text-muted hover:bg-glass hover:text-foreground'
            }`}
          >
            <tab.icon className="w-4 h-4" />
            <span className="text-sm font-medium tracking-tight">{tab.label}</span>
          </button>
        ))}
      </div>

      {/* Content */}
      <div className="flex-1 overflow-auto">
        <GlassPanel variant="elevated" className="h-full p-6">
          {activeTab === 'general' && <GeneralSettings />}
          {activeTab === 'paths' && <PathSettings />}
          {activeTab === 'performance' && <PerformanceSettings />}
        </GlassPanel>
      </div>
    </div>
  )
}

function GeneralSettings() {
  const { config, setConfig, showToast } = useAppStore()

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-medium text-foreground mb-1">Paramètres généraux</h3>
        <p className="text-sm text-muted">Configuration de l'application</p>
      </div>

      <div className="space-y-4">
        <div className="flex items-center justify-between py-4 border-b border-border">
          <div>
            <p className="text-sm font-medium text-foreground">Recherche hybride par défaut</p>
            <p className="text-xs text-muted">Combine recherche sémantique et lexicale</p>
          </div>
          <button
            onClick={() => setConfig({ hybrid_default: !config.hybrid_default })}
            className={`
              relative inline-flex h-6 w-11 items-center rounded-full transition-colors
              ${config.hybrid_default ? 'bg-accent' : 'bg-glass-elevated'}
            `}
          >
            <span
              className={`
                inline-block h-4 w-4 transform rounded-full bg-white transition-transform
                ${config.hybrid_default ? 'translate-x-6' : 'translate-x-1'}
              `}
            />
          </button>
        </div>

        <div className="flex items-center justify-between py-4 border-b border-border">
          <div>
            <p className="text-sm font-medium text-foreground">Démarrage auto du Watcher</p>
            <p className="text-xs text-muted">Démarrer le watcher au lancement</p>
          </div>
          <button
            onClick={() => setConfig({ auto_start_watcher: !config.auto_start_watcher })}
            className={`
              relative inline-flex h-6 w-11 items-center rounded-full transition-colors
              ${config.auto_start_watcher ? 'bg-accent' : 'bg-glass-elevated'}
            `}
          >
            <span
              className={`
                inline-block h-4 w-4 transform rounded-full bg-white transition-transform
                ${config.auto_start_watcher ? 'translate-x-6' : 'translate-x-1'}
              `}
            />
          </button>
        </div>

        <div className="py-4">
          <div className="mb-3">
            <p className="text-sm font-medium text-foreground">Résultats par défaut</p>
            <p className="text-xs text-muted">Nombre de résultats affichés</p>
          </div>
          <div className="flex items-center gap-4">
            <input
              type="range"
              min={5}
              max={50}
              step={5}
              value={config.default_k}
              onChange={(e) => setConfig({ default_k: parseInt(e.target.value) })}
              className="flex-1 h-2 bg-glass-elevated rounded-lg appearance-none cursor-pointer accent-accent"
            />
            <span className="text-sm text-foreground w-12 text-right">{config.default_k}</span>
          </div>
        </div>
      </div>

      <div className="pt-4">
        <Button onClick={() => showToast('Paramètres sauvegardés', 'success')}>
          Sauvegarder
        </Button>
      </div>
    </div>
  )
}

function PathSettings() {
  const { config, setConfig, showToast } = useAppStore()

  const selectWatchFolder = async () => {
    const { open } = await import('@tauri-apps/plugin-dialog')
    const selected = await open({
      directory: true,
      multiple: false,
    })
    
    if (selected && typeof selected === 'string') {
      setConfig({ watch_folder: selected })
      showToast('Dossier de surveillance mis à jour', 'success')
    }
  }

  const selectIndexPath = async () => {
    const { open } = await import('@tauri-apps/plugin-dialog')
    const selected = await open({
      directory: false,
      multiple: false,
      filters: [{
        name: 'Andeks Index',
        extensions: ['lemantiq']
      }]
    })
    
    if (selected && typeof selected === 'string') {
      setConfig({ index_path: selected })
      showToast('Chemin de l\'index mis à jour', 'success')
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-medium text-foreground mb-1">Chemins</h3>
        <p className="text-sm text-muted">Configuration des dossiers et fichiers</p>
      </div>

      <div className="space-y-4">
        <div className="p-4 bg-glass rounded-xl border border-border">
          <div className="flex items-start justify-between mb-3">
            <div>
              <p className="text-sm font-medium text-foreground">Dossier de surveillance</p>
              <p className="text-xs text-muted">Dossier surveillé par le watcher</p>
            </div>
            <Button variant="secondary" size="sm" onClick={selectWatchFolder}>
              Parcourir
            </Button>
          </div>
          <code className="text-xs text-muted font-mono block truncate">
            {config.watch_folder || 'Non configuré'}
          </code>
        </div>

        <div className="p-4 bg-glass rounded-xl border border-border">
          <div className="flex items-start justify-between mb-3">
            <div>
              <p className="text-sm font-medium text-foreground">Index par défaut</p>
              <p className="text-xs text-muted">Index chargé au démarrage</p>
            </div>
            <Button variant="secondary" size="sm" onClick={selectIndexPath}>
              Parcourir
            </Button>
          </div>
          <code className="text-xs text-muted font-mono block truncate">
            {config.index_path || 'Non configuré'}
          </code>
        </div>
      </div>
    </div>
  )
}

function PerformanceSettings() {
  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-medium text-foreground mb-1">Performance</h3>
        <p className="text-sm text-muted">Optimisation et ressources</p>
      </div>

      <div className="space-y-4">
        <div className="p-4 bg-glass rounded-xl border border-border">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm font-medium text-foreground">Index HNSW</p>
              <p className="text-xs text-muted">Accélération vectorielle pour les grandes collections</p>
            </div>
            <div className="text-sm text-success">Actif</div>
          </div>
        </div>

        <div className="p-4 bg-glass rounded-xl border border-border">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm font-medium text-foreground">Indexation parallèle</p>
              <p className="text-xs text-muted">Utilise tous les cœurs CPU disponibles</p>
            </div>
            <div className="text-sm text-success">Actif</div>
          </div>
        </div>

        <div className="p-4 bg-glass rounded-xl border border-border">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm font-medium text-foreground">Compression Zstd</p>
              <p className="text-xs text-muted">Compression des embeddings niveau 3</p>
            </div>
            <div className="text-sm text-success">Actif</div>
          </div>
        </div>
      </div>

      <div className="pt-4 border-t border-border">
        <p className="text-sm text-muted">
          Ces paramètres sont gérés automatiquement par le moteur Andeks.
        </p>
      </div>
    </div>
  )
}
