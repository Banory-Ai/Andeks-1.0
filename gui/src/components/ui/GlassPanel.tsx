import { cn } from '@/lib/utils'
import { cva, type VariantProps } from 'class-variance-authority'
import { forwardRef } from 'react'

const glassVariants = cva(
  'backdrop-blur-glass border transition-all duration-200',
  {
    variants: {
      variant: {
        default: 'bg-glass border-border rounded-2xl',
        elevated: 'bg-glass-elevated border-border/20 shadow-glass rounded-2xl',
        interactive: 'bg-glass border-border rounded-2xl hover:bg-glass-hover cursor-pointer',
        gradient: 'bg-glass border-0 rounded-2xl gradient-border-mask',
        success: 'glass-success rounded-2xl',
        warning: 'glass-warning rounded-2xl',
        error: 'glass-error rounded-2xl',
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

export interface GlassPanelProps 
  extends React.HTMLAttributes<HTMLDivElement>,
    VariantProps<typeof glassVariants> {}

export const GlassPanel = forwardRef<HTMLDivElement, GlassPanelProps>(
  ({ className, variant, size, ...props }, ref) => {
    return (
      <div 
        ref={ref}
        className={cn(glassVariants({ variant, size }), className)}
        {...props}
      />
    )
  }
)
GlassPanel.displayName = 'GlassPanel'
