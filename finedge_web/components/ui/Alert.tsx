'use client'

import { ReactNode } from 'react'
import { cn } from '@/lib/utils'

interface AlertProps {
  title?: string
  children: ReactNode
  variant?: 'default' | 'destructive' | 'success' | 'warning'
  className?: string
}

export function Alert({ title, children, variant = 'default', className }: AlertProps) {
  const base = 'rounded-lg p-3 border '
  const variants: Record<string, string> = {
    default: base + 'bg-muted/50 border-muted',
    destructive: base + 'bg-destructive/10 border-destructive',
    success: base + 'bg-green-50 border-green-200',
    warning: base + 'bg-amber-50 border-amber-200',
  }

  return (
    <div className={cn(variants[variant] ?? variants.default, className)} role="alert">
      {title && <div className="font-semibold mb-1">{title}</div>}
      <div className="text-sm">{children}</div>
    </div>
  )
}

export default Alert
