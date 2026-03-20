import { GlassPanel } from '@/components/ui/GlassPanel'
import { useAppStore } from '@/stores/appStore'

export function ActivityChart() {
  const { indexStats } = useAppStore()

  // Simulated data - in real implementation this would come from backend
  const data = [
    { day: 'Lun', value: 12 },
    { day: 'Mar', value: 19 },
    { day: 'Mer', value: 8 },
    { day: 'Jeu', value: 25 },
    { day: 'Ven', value: 15 },
    { day: 'Sam', value: 5 },
    { day: 'Dim', value: 3 },
  ]

  const maxValue = Math.max(...data.map(d => d.value))

  return (
    <GlassPanel variant="elevated" className="p-6">
      <div className="mb-6">
        <h3 className="text-lg font-medium text-foreground tracking-tight">
          Activité récente
        </h3>
        <p className="text-sm text-muted">
          Documents indexés cette semaine
        </p>
      </div>

      <div className="flex items-end justify-between h-32 gap-2">
        {data.map((item) => (
          <div key={item.day} className="flex-1 flex flex-col items-center gap-2">
            <div 
              className="w-full bg-accent/30 rounded-t-lg transition-all duration-300 hover:bg-accent/50"
              style={{ height: `${(item.value / maxValue) * 100}%` }}
            />
            <span className="text-xs text-muted">{item.day}</span>
          </div>
        ))}
      </div>
    </GlassPanel>
  )
}
