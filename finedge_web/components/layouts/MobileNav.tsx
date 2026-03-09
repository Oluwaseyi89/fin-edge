'use client'

import { useState } from 'react'
import Link from 'next/link'
import { usePathname } from 'next/navigation'
import {
  LayoutDashboard,
  Receipt,
  Wallet,
  FileText,
  Users,
  Settings,
  Menu,
  X,
} from 'lucide-react'
import { Button } from '@/components/ui/Button'
import { cn } from '@/lib/utils'

export function MobileNav() {
  const [isOpen, setIsOpen] = useState(false)
  const pathname = usePathname()

  const menuItems = [
    { icon: LayoutDashboard, label: 'Dashboard', href: '/dashboard' },
    { icon: Receipt, label: 'Expenses', href: '/dashboard/expenses' },
    { icon: Wallet, label: 'Budget', href: '/dashboard/budget' },
    { icon: FileText, label: 'Reports', href: '/dashboard/reports' },
    { icon: Users, label: 'Vendors', href: '/dashboard/vendors' },
    { icon: Settings, label: 'Settings', href: '/dashboard/settings' },
  ]

  return (
    <>
      {/* Bottom Navigation Bar */}
      <nav className="fixed bottom-0 left-0 right-0 z-50 border-t bg-background pb-safe lg:hidden">
        <div className="flex justify-around items-center h-16">
          {menuItems.slice(0, 5).map((item) => {
            const isActive = pathname === item.href
            return (
              <Link
                key={item.href}
                href={item.href}
                className="flex flex-col items-center justify-center flex-1"
              >
                <item.icon
                  className={cn(
                    "h-5 w-5",
                    isActive ? "text-primary" : "text-muted-foreground"
                  )}
                />
                <span
                  className={cn(
                    "text-xs mt-1",
                    isActive ? "text-primary font-medium" : "text-muted-foreground"
                  )}
                >
                  {item.label}
                </span>
              </Link>
            )
          })}
          <button
            onClick={() => setIsOpen(true)}
            className="flex flex-col items-center justify-center flex-1"
          >
            <Menu className="h-5 w-5 text-muted-foreground" />
            <span className="text-xs mt-1 text-muted-foreground">More</span>
          </button>
        </div>
      </nav>

      {/* More Menu Drawer */}
      {isOpen && (
        <>
          <div
            className="fixed inset-0 bg-black/50 z-50 lg:hidden"
            onClick={() => setIsOpen(false)}
          />
          <div className="fixed bottom-0 left-0 right-0 bg-background rounded-t-xl z-50 pb-safe lg:hidden animate-in slide-in-from-bottom">
            <div className="flex items-center justify-between p-4 border-b">
              <h3 className="font-semibold">More Menu</h3>
              <Button
                variant="ghost"
                size="icon-sm"
                onClick={() => setIsOpen(false)}
              >
                <X className="h-4 w-4" />
              </Button>
            </div>
            <div className="p-4">
              {menuItems.slice(5).map((item) => (
                <Link
                  key={item.href}
                  href={item.href}
                  onClick={() => setIsOpen(false)}
                  className="flex items-center gap-3 p-3 rounded-lg hover:bg-accent"
                >
                  <item.icon className="h-5 w-5" />
                  <span>{item.label}</span>
                </Link>
              ))}
            </div>
          </div>
        </>
      )}
    </>
  )
}