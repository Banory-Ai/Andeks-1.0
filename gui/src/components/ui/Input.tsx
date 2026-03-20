import { cn } from '@/lib/utils'
import { forwardRef } from 'react'

export interface InputProps 
  extends React.InputHTMLAttributes<HTMLInputElement> {}

export const Input = forwardRef<HTMLInputElement, InputProps>(
  ({ className, type, ...props }, ref) => {
    return (
      <input
        type={type}
        ref={ref}
        className={cn(
          'flex h-10 w-full rounded-xl border border-border bg-glass px-4 py-2',
          'text-sm text-foreground placeholder:text-muted-subtle',
          'transition-all duration-200',
          'focus:outline-none focus:border-border-focus focus:bg-glass-hover',
          'disabled:cursor-not-allowed disabled:opacity-50',
          className
        )}
        {...props}
      />
    )
  }
)
Input.displayName = 'Input'
