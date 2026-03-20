import { create } from 'zustand'
import type { IndexStats, WatcherStatus, WatcherEvent, AppConfig, View } from '@/types'

interface AppState {
  // Navigation
  currentView: View
  setCurrentView: (view: View) => void
  
  // Index
  indexPath: string | null
  setIndexPath: (path: string | null) => void
  indexLoaded: boolean
  setIndexLoaded: (loaded: boolean) => void
  indexStats: IndexStats | null
  setIndexStats: (stats: IndexStats | null) => void
  refreshStats: () => Promise<void>
  
  // Watcher
  watcherStatus: WatcherStatus
  setWatcherStatus: (status: WatcherStatus) => void
  watcherEvents: WatcherEvent[]
  addWatcherEvent: (event: WatcherEvent) => void
  clearWatcherEvents: () => void
  
  // Config
  config: AppConfig
  setConfig: (config: Partial<AppConfig>) => void
  loadConfig: () => Promise<void>
  saveConfig: () => Promise<void>
  
  // UI
  isLoading: boolean
  setIsLoading: (loading: boolean) => void
  error: string | null
  setError: (error: string | null) => void
  showToast: (message: string, type?: 'success' | 'error' | 'info') => void
  toast: { message: string; type: 'success' | 'error' | 'info'; visible: boolean } | null
  hideToast: () => void
}

export const useAppStore = create<AppState>((set, get) => ({
  // Navigation
  currentView: 'search',
  setCurrentView: (view) => set({ currentView: view }),
  
  // Index
  indexPath: null,
  setIndexPath: (path) => set({ indexPath: path }),
  indexLoaded: false,
  setIndexLoaded: (loaded) => set({ indexLoaded: loaded }),
  indexStats: null,
  setIndexStats: (stats) => set({ indexStats: stats }),
  refreshStats: async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    try {
      const stats = await invoke<IndexStats>('get_index_stats')
      set({ indexStats: stats })
    } catch (error) {
      console.error('Failed to refresh stats:', error)
    }
  },
  
  // Watcher
  watcherStatus: {
    running: false,
    watchFolder: null,
    files_watched: 0,
  },
  setWatcherStatus: (status) => set({ watcherStatus: status }),
  watcherEvents: [],
  addWatcherEvent: (event) => set((state) => ({
    watcherEvents: [event, ...state.watcherEvents].slice(0, 100)
  })),
  clearWatcherEvents: () => set({ watcherEvents: [] }),
  
  // Config
  config: {
    index_path: null,
    watch_folder: null,
    default_k: 10,
    hybrid_default: true,
    auto_start_watcher: false,
  },
  setConfig: (config) => set((state) => ({ 
    config: { ...state.config, ...config } 
  })),
  loadConfig: async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    try {
      const config = await invoke<AppConfig>('get_config')
      set({ config })
    } catch (error) {
      console.error('Failed to load config:', error)
    }
  },
  saveConfig: async () => {
    const { invoke } = await import('@tauri-apps/api/core')
    try {
      await invoke('save_config', { config: get().config })
    } catch (error) {
      console.error('Failed to save config:', error)
    }
  },
  
  // UI
  isLoading: false,
  setIsLoading: (loading) => set({ isLoading: loading }),
  error: null,
  setError: (error) => set({ error }),
  toast: null,
  showToast: (message, type = 'info') => {
    set({ toast: { message, type, visible: true } })
    setTimeout(() => get().hideToast(), 3000)
  },
  hideToast: () => set((state) => ({ 
    toast: state.toast ? { ...state.toast, visible: false } : null 
  })),
}))
