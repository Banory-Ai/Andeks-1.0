import { cn } from '@/lib/utils'
import { forwardRef } from 'react'
import { GlassPanel } from './GlassPanel'

export interface CardProps extends React.HTMLAttributes<HTMLDivElement> {
  header?: React.ReactNode
  footer?: React.ReactNode
  noPadding?: boolean
}

export const Card = forwardRef<HTMLDivElement, CardProps>(
  ({ className, children, header, footer, noPadding = false, ...props }, ref) => {
    return (
      <GlassPanel ref={ref} variant="elevated" className={cn('overflow-hidden', className)} {...props}>
        {header && (
          <div className="px-6 py-4 border-b border-border">
            {header}
          </div>
        )}
        <div className={noPadding ? '' : 'p-6'}>
          {children}
        </div>
        {footer && (
          <div className="px-6 py-4 border-t border-border">
            {footer}
          </div>
        )}
      </GlassPanel>
    )
  }
)
Card.displayName = 'Card'
