 'use client'

import { useState, useEffect } from 'react'
import { useMediaQuery } from '@/lib/hooks/useMediaQuery'
import { Sidebar } from '@/components/layouts/Sidebar'
import { Header } from '@/components/layouts/Header'
import { MobileNav } from '@/components/layouts/MobileNav'
import { ProtectedRoute } from '@/components/auth/ProtectedRoute'
import { cn } from '@/lib/utils'

export default function DashboardLayout({
  children,
}: {
  children: React.ReactNode
}) {
  const [sidebarOpen, setSidebarOpen] = useState(true)
  const isDesktop = useMediaQuery('(min-width: 1024px)')
  const isTablet = useMediaQuery('(min-width: 768px) and (max-width: 1023px)')
  
  // Auto-close sidebar on tablet, open on desktop
  useEffect(() => {
    if (isTablet) {
      setSidebarOpen(false)
    } else if (isDesktop) {
      setSidebarOpen(true)
    }
  }, [isTablet, isDesktop])

  return (
    <div className="min-h-screen bg-background">
      {/* Sidebar - hidden on mobile */}
      <aside
        className={cn(
          "fixed left-0 top-0 z-40 h-screen transition-all duration-300 hidden lg:block",
          sidebarOpen ? "w-64" : "w-20"
        )}
      >
        <Sidebar collapsed={!sidebarOpen} />
      </aside>

      {/* Mobile Navigation */}
      <div className="lg:hidden">
        <MobileNav />
      </div>

      {/* Main Content */}
      <main
        className={cn(
          "min-h-screen transition-all duration-300",
          sidebarOpen ? "lg:ml-64" : "lg:ml-20",
          "pb-16 lg:pb-0" // Padding for mobile nav
        )}
      >
        <Header 
          onMenuClick={() => setSidebarOpen(!sidebarOpen)}
          showMenuButton={isDesktop}
        />
        
        <div className="container px-4 py-6 md:px-6 md:py-8">
          <ProtectedRoute>
            {children}
          </ProtectedRoute>
        </div>
      </main>
    </div>
  )
}