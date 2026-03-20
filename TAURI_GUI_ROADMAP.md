# 🎨 FEUILLE DE ROUTE - INTERFACE TAURI ANDEKS

## 📋 Vue d'ensemble

| Aspect | Détail |
|--------|--------|
| **Projet** | Andeks GUI v1.0 |
| **Stack** | Tauri v2 + React + TypeScript + Tailwind CSS |
| **Style** | Dark mode glassmorphism |
| **Status** | Planification → Implémentation |

---

## 🎨 DESIGN SYSTEM

### Thème Visuel

```
┌─────────────────────────────────────────────────────────────────┐
│  ▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓  │
│  ▓▓  Pure Black (#000000) Background                        ▓▓  │
│  ▓▓                                                         ▓▓  │
│  ▓▓  ┌─────────────────────────────────────────────────┐   ▓▓  │
│  ▓▓  │  Glass Surface (white/5 bg + backdrop-blur)     │   ▓▓  │
│  ▓▓  │  Border: white/10                               │   ▓▓  │
│  ▓▓  │                                                 │   ▓▓  │
│  ▓▓  │  Gradient Accent Border                         │   ▓▓  │
│  ▓▓  └─────────────────────────────────────────────────┘   ▓▓  │
│  ▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓  │
└─────────────────────────────────────────────────────────────────┘
```

### Palette Couleurs

```css
:root {
  /* Backgrounds */
  --bg-primary: #000000;           /* Pure black */
  --bg-elevated: #0a0a0a;          /* Slight elevation */
  --bg-glass: rgba(255, 255, 255, 0.05);  /* Glass surface */
  --bg-glass-hover: rgba(255, 255, 255, 0.08);
  --bg-glass-active: rgba(255, 255, 255, 0.12);
  
  /* Borders */
  --border-subtle: rgba(255, 255, 255, 0.06);
  --border-default: rgba(255, 255, 255, 0.10);
  --border-focus: rgba(255, 255, 255, 0.20);
  --border-accent: linear-gradient(135deg, #3b82f6, #8b5cf6);
  
  /* Text */
  --text-primary: rgba(255, 255, 255, 0.95);
  --text-secondary: rgba(255, 255, 255, 0.60);
  --text-tertiary: rgba(255, 255, 255, 0.40);
  --text-muted: rgba(255, 255, 255, 0.25);
  
  /* Accents */
  --accent-primary: #3b82f6;       /* Blue 500 */
  --accent-secondary: #8b5cf6;     /* Violet 500 */
  --accent-glow: rgba(59, 130, 246, 0.40);
  
  /* Semantic */
  --success: #10b981;
  --warning: #f59e0b;
  --error: #ef4444;
  --info: #06b6d4;
  
  /* Glass Accents */
  --glass-success: rgba(16, 185, 129, 0.15);
  --glass-warning: rgba(245, 158, 11, 0.15);
  --glass-error: rgba(239, 68, 68, 0.15);
}
```

### Typography

```css
:root {
  /* Font Family */
  --font-sans: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  --font-mono: 'JetBrains Mono', 'Fira Code', monospace;
  
  /* Letter Spacing */
  --tracking-tight: -0.02em;       /* Headers */
  --tracking-normal: -0.01em;      /* Body */
  --tracking-wide: 0.02em;         /* Labels, caps */
  
  /* Font Sizes */
  --text-xs: 11px;     /* Labels, badges */
  --text-sm: 13px;     /* Secondary text */
  --text-base: 14px;   /* Body */
  --text-lg: 16px;     /* Emphasis */
  --text-xl: 20px;     /* H3 */
  --text-2xl: 24px;    /* H2 */
  --text-3xl: 32px;    /* H1 */
  
  /* Line Height */
  --leading-tight: 1.2;
  --leading-normal: 1.5;
  --leading-relaxed: 1.7;
}
```

### Effets Glassmorphism

```css
/* Base Glass Card */
.glass-card {
  background: rgba(255, 255, 255, 0.05);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border: 1px solid rgba(255, 255, 255, 0.10);
  border-radius: 16px;
}

/* Elevated Glass */
.glass-elevated {
  background: rgba(255, 255, 255, 0.08);
  backdrop-filter: blur(24px);
  border: 1px solid rgba(255, 255, 255, 0.12);
  box-shadow: 
    0 8px 32px rgba(0, 0, 0, 0.4),
    inset 0 1px 0 rgba(255, 255, 255, 0.05);
}

/* Gradient Border */
.gradient-border {
  position: relative;
  background: rgba(255, 255, 255, 0.05);
  border-radius: 16px;
}

.gradient-border::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 16px;
  padding: 1px;
  background: linear-gradient(135deg, rgba(59, 130, 246, 0.5), rgba(139, 92, 246, 0.5));
  -webkit-mask: 
    linear-gradient(#fff 0 0) content-box, 
    linear-gradient(#fff 0 0);
  mask-composite: exclude;
  pointer-events: none;
}

/* Glow Effects */
.glow-accent {
  box-shadow: 
    0 0 20px rgba(59, 130, 246, 0.3),
    0 0 40px rgba(59, 130, 246, 0.1);
}

/* Liquid Gradient Background */
.liquid-gradient {
  background: 
    radial-gradient(ellipse at 20% 30%, rgba(59, 130, 246, 0.15) 0%, transparent 50%),
    radial-gradient(ellipse at 80% 70%, rgba(139, 92, 246, 0.10) 0%, transparent 50%),
    #000000;
}
```

---

## 🏗️ ARCHITECTURE

### Structure du Projet

```
gui/
├── src-tauri/                       # Backend Rust
│   ├── src/
│   │   ├── main.rs                 # Point d'entrée
│   │   ├── lib.rs                  # Exports
│   │   ├── commands/               # Commandes Tauri
│   │   │   ├── mod.rs
│   │   │   ├── search.rs
│   │   │   ├── index.rs
│   │   │   ├── documents.rs
│   │   │   ├── watcher.rs
│   │   │   └── config.rs
│   │   ├── state.rs                # État global
│   │   ├── models.rs               # DTOs
│   │   └── error.rs                # Gestion erreurs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                             # Frontend React
│   ├── components/                  # Composants UI
│   │   ├── ui/                     # Primitives
│   │   │   ├── Button.tsx
│   │   │   ├── Card.tsx
│   │   │   ├── Input.tsx
│   │   │   ├── GlassPanel.tsx
│   │   │   ├── GradientBorder.tsx
│   │   │   └── Badge.tsx
│   │   ├── layout/
│   │   │   ├── Sidebar.tsx
│   │   │   ├── Header.tsx
│   │   │   └── MainLayout.tsx
│   │   ├── search/
│   │   │   ├── SearchBar.tsx
│   │   │   ├── SearchResults.tsx
│   │   │   ├── ResultCard.tsx
│   │   │   └── SearchFilters.tsx
│   │   ├── documents/
│   │   │   ├── DocumentList.tsx
│   │   │   ├── DocumentCard.tsx
│   │   │   ├── FileUploader.tsx
│   │   │   └── ImportModal.tsx
│   │   ├── dashboard/
│   │   │   ├── StatsGrid.tsx
│   │   │   ├── ActivityChart.tsx
│   │   │   ├── IndexHealth.tsx
│   │   │   └── WatcherStatus.tsx
│   │   └── settings/
│   │       ├── SettingsPanel.tsx
│   │       ├── PathConfig.tsx
│   │       └── MaintenanceTools.tsx
│   ├── hooks/                       # Hooks personnalisés
│   │   ├── useSearch.ts
│   │   ├── useIndex.ts
│   │   ├── useWatcher.ts
│   │   └── useConfig.ts
│   ├── stores/                      # État global
│   │   └── appStore.ts
│   ├── services/                    # API Tauri
│   │   └── tauriService.ts
│   ├── types/                       # Types TypeScript
│   │   └── index.ts
│   ├── styles/                      # Styles globaux
│   │   ├── globals.css
│   │   └── glassmorphism.css
│   ├── App.tsx
│   └── main.tsx
├── public/
├── package.json
├── tailwind.config.ts
├── tsconfig.json
└── index.html
```

---

## 📦 PHASES D'IMPLÉMENTATION

### **PHASE 1 : Fondation (Jours 1-5)**

#### Jour 1-2 : Setup Projet
```bash
# Initialisation
cd gui
npm create tauri-app@latest . -- --template react-ts

# Dépendances
npm install \
  @tauri-apps/api@^2.0 \
  @tauri-apps/plugin-dialog@^2.0 \
  @tauri-apps/plugin-fs@^2.0 \
  @tauri-apps/plugin-shell@^2.0 \
  @tauri-apps/plugin-notification@^2.0 \
  zustand@^4.5 \
  @tanstack/react-query@^5 \
  framer-motion@^11 \
  lucide-react@^0.400 \
  @radix-ui/react-dialog \
  @radix-ui/react-dropdown-menu \
  @radix-ui/react-slider \
  @radix-ui/react-switch \
  @radix-ui/react-tooltip \
  @radix-ui/react-scroll-area \
  recharts@^2.12 \
  date-fns@^3

# Dev dependencies
npm install -D \
  tailwindcss@^3.4 \
  postcss@^8 \
  autoprefixer@^10 \
  @types/node
```

#### Jour 2-3 : Configuration Tailwind + Design System

**`tailwind.config.ts`**
```typescript
import type { Config } from 'tailwindcss'

export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  darkMode: 'class',
  theme: {
    extend: {
      colors: {
        background: '#000000',
        foreground: 'rgba(255, 255, 255, 0.95)',
        glass: {
          DEFAULT: 'rgba(255, 255, 255, 0.05)',
          hover: 'rgba(255, 255, 255, 0.08)',
          active: 'rgba(255, 255, 255, 0.12)',
          elevated: 'rgba(255, 255, 255, 0.08)',
        },
        border: {
          subtle: 'rgba(255, 255, 255, 0.06)',
          DEFAULT: 'rgba(255, 255, 255, 0.10)',
          focus: 'rgba(255, 255, 255, 0.20)',
        },
        accent: {
          DEFAULT: '#3b82f6',
          secondary: '#8b5cf6',
          glow: 'rgba(59, 130, 246, 0.40)',
        },
        muted: {
          DEFAULT: 'rgba(255, 255, 255, 0.60)',
          foreground: 'rgba(255, 255, 255, 0.40)',
          subtle: 'rgba(255, 255, 255, 0.25)',
        },
      },
      fontFamily: {
        sans: ['Inter', 'system-ui', 'sans-serif'],
        mono: ['JetBrains Mono', 'monospace'],
      },
      letterSpacing: {
        tighter: '-0.02em',
        tight: '-0.01em',
      },
      backdropBlur: {
        glass: '20px',
      },
      boxShadow: {
        'glass': '0 8px 32px rgba(0, 0, 0, 0.4)',
        'glow': '0 0 20px rgba(59, 130, 246, 0.3)',
      },
      animation: {
        'pulse-slow': 'pulse 3s ease-in-out infinite',
        'gradient': 'gradient 8s ease infinite',
      },
      keyframes: {
        gradient: {
          '0%, 100%': { backgroundPosition: '0% 50%' },
          '50%': { backgroundPosition: '100% 50%' },
        },
      },
    },
  },
  plugins: [],
} satisfies Config
```

**`src/styles/glassmorphism.css`**
```css
@layer components {
  .glass {
    @apply bg-glass backdrop-blur-glass border border-border rounded-2xl;
  }
  
  .glass-elevated {
    @apply bg-glass-elevated backdrop-blur-glass border border-border 
           shadow-glass rounded-2xl;
  }
  
  .glass-hover {
    @apply transition-all duration-200 hover:bg-glass-hover;
  }
  
  .gradient-border-mask {
    position: relative;
  }
  
  .gradient-border-mask::before {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    padding: 1px;
    background: linear-gradient(135deg, rgba(59, 130, 246, 0.5), rgba(139, 92, 246, 0.5));
    -webkit-mask: 
      linear-gradient(#fff 0 0) content-box, 
      linear-gradient(#fff 0 0);
    -webkit-mask-composite: xor;
    mask-composite: exclude;
    pointer-events: none;
  }
  
  .text-gradient {
    @apply bg-clip-text text-transparent bg-gradient-to-r from-accent to-accent-secondary;
  }
  
  .glow-accent {
    box-shadow: 0 0 20px rgba(59, 130, 246, 0.3), 0 0 40px rgba(59, 130, 246, 0.1);
  }
}
```

#### Jour 3-4 : Composants UI Primitives

**`src/components/ui/GlassPanel.tsx`**
```tsx
import { cn } from '@/lib/utils'
import { cva, type VariantProps } from 'class-variance-authority'

const glassVariants = cva(
  'backdrop-blur-glass border transition-all duration-200',
  {
    variants: {
      variant: {
        default: 'bg-glass border-border rounded-2xl',
        elevated: 'bg-glass-elevated border-border/20 shadow-glass rounded-2xl',
        interactive: 'bg-glass border-border rounded-2xl hover:bg-glass-hover cursor-pointer',
        gradient: 'bg-glass border-0 rounded-2xl gradient-border-mask',
      },
      size: {
        sm: 'p-3',
        md: 'p-4',
        lg: 'p-6',
      },
    },
    defaultVariants: {
      variant: 'default',
      size: 'md',
    },
  }
)

interface GlassPanelProps 
  extends React.HTMLAttributes<HTMLDivElement>,
    VariantProps<typeof glassVariants> {}

export function GlassPanel({ 
  className, 
  variant, 
  size, 
  ...props 
}: GlassPanelProps) {
  return (
    <div 
      className={cn(glassVariants({ variant, size }), className)}
      {...props}
    />
  )
}
```

**`src/components/ui/Button.tsx`**
```tsx
const buttonVariants = cva(
  'inline-flex items-center justify-center gap-2 rounded-xl text-sm font-medium ' +
  'tracking-tight transition-all duration-200 focus-visible:outline-none ' +
  'focus-visible:ring-2 focus-visible:ring-accent/50 disabled:pointer-events-none disabled:opacity-50',
  {
    variants: {
      variant: {
        default: 'bg-accent text-white hover:bg-accent/90 shadow-glow',
        secondary: 'bg-glass border border-border text-foreground hover:bg-glass-hover',
        ghost: 'text-muted hover:text-foreground hover:bg-glass',
        glass: 'bg-glass border border-border text-foreground hover:bg-glass-hover',
        gradient: 'gradient-border-mask bg-glass text-foreground hover:bg-glass-hover',
      },
      size: {
        sm: 'h-8 px-3 text-xs',
        md: 'h-10 px-4',
        lg: 'h-12 px-6 text-base',
        icon: 'h-10 w-10',
      },
    },
    defaultVariants: {
      variant: 'default',
      size: 'md',
    },
  }
)
```

#### Jour 4-5 : Setup Backend Rust

**`src-tauri/Cargo.toml`**
```toml
[package]
name = "andeks-gui"
version = "1.0.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.35", features = ["full"] }
anyhow = "1.0"
tauri = { version = "2.0", features = [] }
tauri-plugin-dialog = "2.0"
tauri-plugin-fs = "2.0"
tauri-plugin-shell = "2.0"
tauri-plugin-notification = "2.0"

# Core Lemantiq (local dependency)
lemantiq = { path = ".." }

[features]
default = ["lemantiq/multilingual"]
```

**`src-tauri/src/state.rs`**
```rust
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use lemantiq::LoadedIndex;

pub struct AppState {
    pub index_path: RwLock<Option<PathBuf>>,
    pub loaded_index: RwLock<Option<Arc<LoadedIndex>>>,
    pub config: RwLock<AppConfig>,
    pub watcher_handle: RwLock<Option<tauri::async_runtime::JoinHandle<()>>>,
    pub watcher_running: RwLock<bool>,
}

pub struct AppConfig {
    pub index_path: Option<PathBuf>,
    pub watch_folder: Option<PathBuf>,
    pub default_k: usize,
    pub hybrid_default: bool,
    pub auto_start_watcher: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            index_path: None,
            watch_folder: None,
            default_k: 10,
            hybrid_default: true,
            auto_start_watcher: false,
        }
    }
}
```

---

### **PHASE 2 : Interface Recherche (Jours 6-10)**

#### Jour 6-7 : SearchBar Component

**Design:**
```
┌─────────────────────────────────────────────────────────────────┐
│                                                                 │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │ 🔍  │  Rechercher dans vos documents...         │ ⚙️  │   │
│   └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │  🌐 Hybride  │  ──────●──────  │  10 résultats  │  ⚡  │   │
│   └─────────────────────────────────────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

**`src/components/search/SearchBar.tsx`**
```tsx
import { useState, useCallback } from 'react'
import { motion } from 'framer-motion'
import { Search, Settings2, Sparkles } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { Slider } from '@radix-ui/react-slider'
import { Switch } from '@radix-ui/react-switch'

interface SearchOptions {
  hybrid: boolean
  precise: boolean
  k: number
}

interface SearchBarProps {
  onSearch: (query: string, options: SearchOptions) => void
  loading?: boolean
}

export function SearchBar({ onSearch, loading }: SearchBarProps) {
  const [query, setQuery] = useState('')
  const [options, setOptions] = useState<SearchOptions>({
    hybrid: true,
    precise: false,
    k: 10,
  })
  const [showOptions, setShowOptions] = useState(false)

  const handleSubmit = useCallback((e: React.FormEvent) => {
    e.preventDefault()
    if (query.trim()) {
      onSearch(query.trim(), options)
    }
  }, [query, options, onSearch])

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
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Rechercher dans vos documents..."
            className="flex-1 bg-transparent border-0 outline-none text-foreground 
                       placeholder:text-muted-subtle text-base tracking-tight"
          />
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
              <Switch
                checked={options.hybrid}
                onCheckedChange={(checked) => 
                  setOptions(prev => ({ ...prev, hybrid: checked }))
                }
              />
            </div>
            
            <div className="space-y-2">
              <div className="flex justify-between text-sm">
                <span className="text-muted">Nombre de résultats</span>
                <span className="text-foreground">{options.k}</span>
              </div>
              <Slider
                value={[options.k]}
                onValueChange={([k]) => setOptions(prev => ({ ...prev, k }))}
                min={5}
                max={50}
                step={5}
                className="w-full"
              />
            </div>
          </GlassPanel>
        </motion.div>
      )}
    </div>
  )
}
```

#### Jour 8-9 : SearchResults + ResultCard

**`src/components/search/ResultCard.tsx`**
```tsx
import { motion } from 'framer-motion'
import { FileText, ExternalLink, Copy, Trash2 } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import type { SearchResult } from '@/types'

interface ResultCardProps {
  result: SearchResult
  index: number
  highlightTerms: string[]
  onOpen: (path: string) => void
  onCopy: (path: string) => void
  onDelete: (path: string) => void
}

export function ResultCard({ 
  result, 
  index, 
  highlightTerms,
  onOpen, 
  onCopy, 
  onDelete 
}: ResultCardProps) {
  const highlightText = (text: string) => {
    if (!highlightTerms.length) return text
    
    const regex = new RegExp(`(${highlightTerms.join('|')})`, 'gi')
    const parts = text.split(regex)
    
    return parts.map((part, i) => 
      regex.test(part) ? (
        <mark key={i} className="bg-accent/30 text-accent rounded px-0.5">
          {part}
        </mark>
      ) : part
    )
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ delay: index * 0.05 }}
    >
      <GlassPanel variant="interactive" className="group">
        <div className="flex items-start gap-4">
          <div className="p-3 rounded-xl bg-glass border border-border">
            <FileText className="w-5 h-5 text-accent" />
          </div>
          
          <div className="flex-1 min-w-0">
            <div className="flex items-center justify-between mb-2">
              <h3 className="text-sm font-medium text-foreground tracking-tight truncate">
                {result.document.split('\\').pop()}
              </h3>
              <span className="text-xs text-accent font-mono">
                {(result.score * 100).toFixed(1)}%
              </span>
            </div>
            
            <p className="text-sm text-muted leading-relaxed line-clamp-3 mb-3">
              {highlightText(result.snippet)}
            </p>
            
            <div className="flex items-center justify-between">
              <span className="text-xs text-muted-subtle font-mono truncate max-w-[60%]">
                {result.document}
              </span>
              
              <div className="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                <Button variant="ghost" size="icon" className="h-8 w-8">
                  <ExternalLink className="w-3.5 h-3.5" />
                </Button>
                <Button variant="ghost" size="icon" className="h-8 w-8">
                  <Copy className="w-3.5 h-3.5" />
                </Button>
                <Button variant="ghost" size="icon" className="h-8 w-8 text-error">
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
```

#### Jour 9-10 : Page Recherche Complète

---

### **PHASE 3 : Dashboard & Stats (Jours 11-14)**

#### Jour 11-12 : StatsGrid Component

**`src/components/dashboard/StatsGrid.tsx`**
```tsx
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
      label: 'Taille',
      value: `${stats.indexSizeMB.toFixed(1)} MB`,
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
```

#### Jour 13-14 : WatcherStatus + IndexHealth

---

### **PHASE 4 : Gestion Documents (Jours 15-18)**

#### Jour 15-16 : FileUploader avec Drag & Drop

**`src/components/documents/FileUploader.tsx`**
```tsx
import { useCallback, useState } from 'react'
import { motion, AnimatePresence } from 'framer-motion'
import { Upload, File, X, Check } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'

interface FileUpload {
  file: File
  id: string
  status: 'pending' | 'uploading' | 'done' | 'error'
  progress: number
}

export function FileUploader() {
  const [files, setFiles] = useState<FileUpload[]>([])
  const [isDragging, setIsDragging] = useState(false)

  const onDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault()
    setIsDragging(false)
    
    const droppedFiles = Array.from(e.dataTransfer.files).filter(file => 
      ['application/pdf', 
       'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
       'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
       'text/plain'].includes(file.type)
    )
    
    // Add to queue...
  }, [])

  return (
    <div className="space-y-4">
      <GlassPanel
        variant={isDragging ? 'gradient' : 'default'}
        className={`p-8 border-2 border-dashed transition-all duration-200 ${
          isDragging ? 'border-accent' : 'border-border'
        }`}
        onDragOver={(e) => { e.preventDefault(); setIsDragging(true) }}
        onDragLeave={() => setIsDragging(false)}
        onDrop={onDrop}
      >
        <div className="flex flex-col items-center justify-center text-center">
          <div className={`p-4 rounded-2xl mb-4 transition-colors ${
            isDragging ? 'bg-accent/20' : 'bg-glass'
          }`}>
            <Upload className={`w-8 h-8 ${isDragging ? 'text-accent' : 'text-muted'}`} />
          </div>
          <p className="text-foreground font-medium tracking-tight mb-1">
            Glissez vos fichiers ici
          </p>
          <p className="text-sm text-muted mb-4">
            PDF, DOCX, XLSX, TXT jusqu'à 50MB
          </p>
          <Button variant="secondary" size="sm">
            Parcourir
          </Button>
        </div>
      </GlassPanel>
      
      {/* File list... */}
    </div>
  )
}
```

#### Jour 17-18 : DocumentList avec filtres

---

### **PHASE 5 : Watcher Intégré (Jours 19-22)**

#### Jour 19-20 : Interface Watcher

**`src/components/dashboard/WatcherPanel.tsx`**
```tsx
import { motion } from 'framer-motion'
import { Eye, EyeOff, Folder, Play, Square, Activity } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { ScrollArea } from '@radix-ui/react-scroll-area'
import type { WatcherStatus, WatcherEvent } from '@/types'

interface WatcherPanelProps {
  status: WatcherStatus
  events: WatcherEvent[]
  onStart: () => void
  onStop: () => void
}

export function WatcherPanel({ status, events, onStart, onStop }: WatcherPanelProps) {
  return (
    <GlassPanel variant="elevated" className="overflow-hidden">
      <div className="p-5 border-b border-border">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className={`p-2 rounded-xl ${status.running ? 'bg-emerald-500/10' : 'bg-glass'}`}>
              {status.running ? (
                <Eye className="w-5 h-5 text-emerald-400" />
              ) : (
                <EyeOff className="w-5 h-5 text-muted" />
              )}
            </div>
            <div>
              <h3 className="text-sm font-medium text-foreground tracking-tight">
                Watcher {status.running ? 'actif' : 'inactif'}
              </h3>
              <p className="text-xs text-muted">
                {status.watchFolder || 'Aucun dossier configuré'}
              </p>
            </div>
          </div>
          
          <Button
            variant={status.running ? 'ghost' : 'default'}
            size="sm"
            onClick={status.running ? onStop : onStart}
            className={status.running ? 'text-error' : ''}
          >
            {status.running ? (
              <><Square className="w-4 h-4 mr-2" /> Arrêter</>
            ) : (
              <><Play className="w-4 h-4 mr-2" /> Démarrer</>
            )}
          </Button>
        </div>
      </div>
      
      <ScrollArea className="h-48">
        <div className="p-3 space-y-2">
          {events.map((event, i) => (
            <motion.div
              key={i}
              initial={{ opacity: 0, x: -20 }}
              animate={{ opacity: 1, x: 0 }}
              className="flex items-center gap-3 text-sm p-2 rounded-lg bg-glass/50"
            >
              <span className="text-xs text-muted-subtle font-mono">
                {event.time}
              </span>
              <span className={`
                ${event.type === 'created' ? 'text-emerald-400' : ''}
                ${event.type === 'deleted' ? 'text-error' : ''}
                ${event.type === 'modified' ? 'text-amber-400' : ''}
              `}>
                {event.type === 'created' && '+'}
                {event.type === 'deleted' && '-'}
                {event.type === 'modified' && '⟳'}
              </span>
              <span className="text-muted truncate">{event.filename}</span>
            </motion.div>
          ))}
        </div>
      </ScrollArea>
    </GlassPanel>
  )
}
```

#### Jour 21-22 : Intégration notify crate (Rust)

**`src-tauri/src/watcher.rs`**
```rust
use notify::{Watcher, RecursiveMode, watcher, DebouncedEvent};
use std::sync::mpsc::channel;
use std::time::Duration;
use std::path::PathBuf;
use tauri::Manager;

pub struct FileWatcher {
    watcher: notify::RecommendedWatcher,
    tx: std::sync::mpsc::Sender<DebouncedEvent>,
}

impl FileWatcher {
    pub fn new(
        folder: PathBuf,
        index_path: PathBuf,
        app_handle: tauri::AppHandle,
    ) -> anyhow::Result<Self> {
        let (tx, rx) = channel();
        let mut watcher = watcher(tx, Duration::from_secs(1))?;
        
        watcher.watch(&folder, RecursiveMode::Recursive)?;
        
        // Spawn thread for event handling
        std::thread::spawn(move || {
            loop {
                match rx.recv() {
                    Ok(event) => {
                        handle_event(event, &index_path, &app_handle);
                    }
                    Err(e) => eprintln!("Watch error: {:?}", e),
                }
            }
        });
        
        Ok(Self { watcher, tx })
    }
}

fn handle_event(
    event: DebouncedEvent,
    index_path: &PathBuf,
    app_handle: &tauri::AppHandle,
) {
    use notify::DebouncedEvent::*;
    
    match event {
        Create(path) | Write(path) => {
            if is_supported_file(&path) {
                // Call lemantiq::import_xxx
                // Emit event to frontend
                app_handle.emit_all("watcher:file-created", &path).ok();
            }
        }
        Remove(path) => {
            // Call lemantiq::delete
            app_handle.emit_all("watcher:file-removed", &path).ok();
        }
        Rename(from, to) => {
            // Delete old, import new
        }
        _ => {}
    }
}
```

---

### **PHASE 6 : Settings & Polish (Jours 23-26)**

#### Jour 23-24 : Settings Panel

**`src/components/settings/SettingsPanel.tsx`**
```tsx
import { useState } from 'react'
import { motion } from 'framer-motion'
import { Folder, Database, Settings, Bell } from 'lucide-react'
import { GlassPanel } from '@/components/ui/GlassPanel'
import { Button } from '@/components/ui/Button'
import { Switch } from '@radix-ui/react-switch'
import { Slider } from '@radix-ui/react-slider'

const tabs = [
  { id: 'general', label: 'Général', icon: Settings },
  { id: 'paths', label: 'Chemins', icon: Folder },
  { id: 'performance', label: 'Performance', icon: Database },
]

export function SettingsPanel() {
  const [activeTab, setActiveTab] = useState('general')

  return (
    <div className="flex h-full gap-6">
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
      <div className="flex-1">
        <GlassPanel variant="elevated" className="h-full p-6">
          {activeTab === 'general' && <GeneralSettings />}
          {activeTab === 'paths' && <PathSettings />}
          {activeTab === 'performance' && <PerformanceSettings />}
        </GlassPanel>
      </div>
    </div>
  )
}
```

#### Jour 25-26 : Animations polish + Raccourcis clavier

---

## 🔌 API TAURI COMPLÈTE

### Commandes Rust à Implémenter

```rust
// ==================== RECHERCHE ====================

#[tauri::command]
async fn search(
    query: String,
    hybrid: bool,
    precise: bool,
    k: usize,
    state: State<'_, AppState>
) -> Result<Vec<SearchResultDto>, String> {
    // Implémentation avec lemantiq::LoadedIndex
}

#[tauri::command]
async fn get_search_suggestions(
    partial: String,
    state: State<'_, AppState>
) -> Result<Vec<String>, String> {
    // Autocomplétion basique
}

// ==================== INDEX ====================

#[tauri::command]
async fn load_index(
    path: String,
    state: State<'_, AppState>
) -> Result<IndexInfo, String> {
    let loaded = lemantiq::LoadedIndex::load(PathBuf::from(&path))
        .map_err(|e| e.to_string())?;
    
    let mut state_index = state.loaded_index.write().unwrap();
    *state_index = Some(Arc::new(loaded));
    
    let mut state_path = state.index_path.write().unwrap();
    *state_path = Some(PathBuf::from(path));
    
    Ok(IndexInfo {
        document_count: state_index.as_ref().unwrap().index.docs.len(),
        chunk_count: state_index.as_ref().unwrap().index.chunks.len(),
        hnsw_enabled: state_index.as_ref().unwrap().hnsw.is_some(),
    })
}

#[tauri::command]
async fn create_index_from_folder(
    folder: String,
    output: String,
    state: State<'_, AppState>
) -> Result<ProgressStream, String> {
    // Progression en streaming
}

#[tauri::command]
async fn sync_folder(
    folder: String,
    state: State<'_, AppState>
) -> Result<SyncResult, String> {
    let index_path = state.index_path.read().unwrap()
        .clone()
        .ok_or("No index loaded")?;
    
    let (added, skipped, deleted) = lemantiq::sync_directory(
        PathBuf::from(folder),
        &index_path
    ).map_err(|e| e.to_string())?;
    
    // Reload index after sync
    
    Ok(SyncResult { added, skipped, deleted })
}

#[tauri::command]
async fn consolidate_index(state: State<'_, AppState>) -> Result<String, String> {
    let index_path = state.index_path.read().unwrap()
        .clone()
        .ok_or("No index loaded")?;
    
    lemantiq::consolidate_index(&index_path)
        .map_err(|e| e.to_string())?;
    
    Ok("Index consolidé avec succès".into())
}

// ==================== DOCUMENTS ====================

#[tauri::command]
async fn import_files(
    files: Vec<String>,
    state: State<'_, AppState>
) -> Result<ImportResult, String> {
    let index_path = state.index_path.read().unwrap()
        .clone()
        .ok_or("No index loaded")?;
    
    let mut total_chunks = 0;
    
    for file in files {
        let path = PathBuf::from(&file);
        let extension = path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        
        let entries = match extension.as_str() {
            "pdf" => lemantiq::import_pdf(&path),
            "docx" => lemantiq::import_docx(&path),
            "xlsx" => lemantiq::import_xlsx(&path),
            "txt" => lemantiq::import_txt(&path),
            _ => continue,
        }.map_err(|e| e.to_string())?;
        
        for entry in entries {
            lemantiq::append_delta(&index_path, &entry)
                .map_err(|e| e.to_string())?;
            total_chunks += 1;
        }
    }
    
    Ok(ImportResult { 
        files_processed: files.len(),
        chunks_added: total_chunks 
    })
}

#[tauri::command]
async fn delete_document(
    doc_path: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let index_path = state.index_path.read().unwrap()
        .clone()
        .ok_or("No index loaded")?;
    
    let entry = lemantiq::index::DeltaEntry::Delete { doc: doc_path };
    lemantiq::append_delta(&index_path, &entry)
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
fn list_documents(
    page: usize,
    limit: usize,
    filter: Option<String>,
    state: State<'_, AppState>
) -> Result<DocumentList, String> {
    let loaded = state.loaded_index.read().unwrap();
    let index = loaded.as_ref().ok_or("No index loaded")?;
    
    // Pagination et filtrage
    let docs: Vec<DocumentInfo> = index.index.docs
        .iter()
        .enumerate()
        .filter(|(_, d)| filter.as_ref().map(|f| d.contains(f)).unwrap_or(true))
        .skip(page * limit)
        .take(limit)
        .map(|(i, path)| DocumentInfo {
            path: path.clone(),
            chunk_count: index.index.chunks.iter()
                .enumerate()
                .filter(|(j, _)| index.index.docs[*j] == *path)
                .count(),
        })
        .collect();
    
    Ok(DocumentList { 
        documents: docs,
        total: index.index.docs.len(),
        page,
        total_pages: (index.index.docs.len() + limit - 1) / limit,
    })
}

// ==================== STATS ====================

#[tauri::command]
fn get_index_stats(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let loaded = state.loaded_index.read().unwrap();
    let index = loaded.as_ref().ok_or("No index loaded")?;
    
    let index_path = state.index_path.read().unwrap();
    let metadata = std::fs::metadata(index_path.as_ref().unwrap())
        .map_err(|e| e.to_string())?;
    
    Ok(IndexStats {
        total_documents: index.index.docs.len(),
        total_chunks: index.index.chunks.len(),
        index_size_mb: metadata.len() as f64 / 1_048_576.0,
        hnsw_enabled: index.hnsw.is_some(),
        pending_deltas: 0, // TODO: read delta file
        deleted_docs: index.deleted_docs.len(),
    })
}

// ==================== WATCHER ====================

#[tauri::command]
async fn start_watcher(
    folder: String,
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle
) -> Result<(), String> {
    let index_path = state.index_path.read().unwrap()
        .clone()
        .ok_or("No index loaded")?;
    
    let watcher = FileWatcher::new(
        PathBuf::from(folder),
        index_path,
        app_handle
    ).map_err(|e| e.to_string())?;
    
    let mut running = state.watcher_running.write().unwrap();
    *running = true;
    
    Ok(())
}

#[tauri::command]
async fn stop_watcher(state: State<'_, AppState>) -> Result<(), String> {
    let mut running = state.watcher_running.write().unwrap();
    *running = false;
    // TODO: Proper watcher cleanup
    Ok(())
}

#[tauri::command]
fn is_watcher_running(state: State<'_, AppState>) -> bool {
    *state.watcher_running.read().unwrap()
}

// ==================== CONFIG ====================

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfigDto {
    let config = state.config.read().unwrap();
    AppConfigDto {
        index_path: config.index_path.as_ref().map(|p| p.to_string_lossy().to_string()),
        watch_folder: config.watch_folder.as_ref().map(|p| p.to_string_lossy().to_string()),
        default_k: config.default_k,
        hybrid_default: config.hybrid_default,
        auto_start_watcher: config.auto_start_watcher,
    }
}

#[tauri::command]
fn save_config(
    config: AppConfigDto,
    state: State<'_, AppState>
) -> Result<(), String> {
    let mut cfg = state.config.write().unwrap();
    cfg.index_path = config.index_path.map(PathBuf::from);
    cfg.watch_folder = config.watch_folder.map(PathBuf::from);
    cfg.default_k = config.default_k;
    cfg.hybrid_default = config.hybrid_default;
    cfg.auto_start_watcher = config.auto_start_watcher;
    
    // TODO: Persist to file
    Ok(())
}

// ==================== UTILS ====================

#[tauri::command]
async fn open_document(path: String) -> Result<(), String> {
    open::that(path).map_err(|e| e.to_string())
}
```

---

## 📅 TIMELINE DÉTAILLÉE

```
Semaine 1: Fondation
├── J1-2  │ Setup Tauri + React + dépendances
├── J3    │ Configuration Tailwind + Design System
├── J4    │ Composants UI primitives (Button, Card, GlassPanel)
└── J5    │ Architecture Rust (state, models, error handling)

Semaine 2: Recherche
├── J6-7  │ SearchBar avec glassmorphism + options
├── J8    │ ResultCard avec highlighting
├── J9    │ Liste résultats + animations
└── J10   │ Tests performance + optimisations

Semaine 3: Dashboard & Stats
├── J11-12│ StatsGrid avec glass cards
├── J13   │ IndexHealth + métriques
├── J14   │ ActivityChart (Recharts)
└── J15   │ Intégration dashboard

Semaine 4: Documents
├── J16-17│ FileUploader drag & drop
├── J18   │ DocumentList + filtres
├── J19   │ Import modal + progression
└── J20   │ Actions (ouvrir, copier, supprimer)

Semaine 5: Watcher
├── J21-22│ Interface Watcher panel
├── J23   │ Intégration notify crate
├── J24   │ Events temps réel (WebSocket/SSE)
└── J25   │ Tests surveillance fichiers

Semaine 6: Polish & Release
├── J26-27│ Settings panel complet
├── J28   │ Thème dark finalisé + glassmorphism polish
├── J29   │ Raccourcis clavier (Cmd+K, etc.)
├── J30   │ Documentation + packaging
└── J31   │ Tests finaux + release
```

---

## 🎯 CHECKLIST FEATURES

### Core Features
- [ ] Chargement index
- [ ] Recherche sémantique
- [ ] Recherche hybride
- [ ] Résultats avec highlighting
- [ ] Import multi-fichiers
- [ ] Sync dossier
- [ ] Suppression documents
- [ ] Consolidation index
- [ ] Watcher temps réel
- [ ] Dashboard stats

### Design System
- [ ] Dark mode pure black
- [ ] Glassmorphism cards
- [ ] Gradient borders
- [ ] Typography tight tracking
- [ ] Muted grays
- [ ] Animations fluides
- [ ] Glow effects

### UX
- [ ] Raccourcis clavier
- [ ] Drag & drop
- [ ] Progress indicators
- [ ] Toast notifications
- [ ] Empty states
- [ ] Error boundaries
- [ ] Loading skeletons

---

## 🚀 COMMANDES RAPIDES

```bash
# Démarrage développement
cd gui
npm install
npm run tauri dev

# Build production
npm run tauri build

# Lint + Format
npm run lint
npm run format

# Tests
cargo test --manifest-path src-tauri/Cargo.toml
npm test
```

---

**Document version:** 1.0  
**Last updated:** 2026-03-19  
**Status:** Ready for implementation
