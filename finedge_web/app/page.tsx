import Link from 'next/link'
import { ArrowRight, TrendingUp, Shield, Zap, BarChart3, Users } from 'lucide-react'
import { Button } from '@/components/ui/Button'

export default function Home() {
  return (
    <div className="flex min-h-screen flex-col">
      {/* Navigation */}
      <nav className="sticky top-0 z-50 w-full border-b bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/60">
        <div className="container flex h-16 items-center justify-between">
          <div className="flex items-center gap-2">
            <TrendingUp className="h-6 w-6 text-primary" />
            <span className="text-xl font-bold">FinEdge</span>
          </div>
          
          {/* Desktop Navigation */}
          <div className="hidden md:flex md:gap-6">
            <Link href="#features" className="text-sm hover:text-primary transition-colors">
              Features
            </Link>
            <Link href="#pricing" className="text-sm hover:text-primary transition-colors">
              Pricing
            </Link>
            <Link href="#about" className="text-sm hover:text-primary transition-colors">
              About
            </Link>
          </div>

          <div className="flex items-center gap-4">
            <Link href="/login" className="hidden sm:inline-block text-sm hover:text-primary">
              Log in
            </Link>
            <Button size="sm" className="hidden sm:inline-flex">
              Start Free Trial
            </Button>
            {/* Mobile Menu Button */}
            <button className="md:hidden p-2">
              <svg className="h-6 w-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 12h16M4 18h16" />
              </svg>
            </button>
          </div>
        </div>
      </nav>

      {/* Hero Section */}
      <section className="container px-4 py-12 md:py-24 lg:py-32">
        <div className="grid gap-8 lg:grid-cols-2 lg:gap-12 items-center">
          <div className="flex flex-col items-start gap-4">
            <h1 className="heading-responsive">
              Smart Financial Edge for Your Business
            </h1>
            <p className="text-responsive-md text-muted-foreground">
              Streamline expense tracking, budget management, and financial reporting for your SME with FinEdge.
            </p>
            <div className="flex flex-col xs:flex-row gap-4 w-full xs:w-auto">
              <Button size="lg" className="w-full xs:w-auto">
                Get Started Free
                <ArrowRight className="ml-2 h-4 w-4" />
              </Button>
              <Button size="lg" variant="outline" className="w-full xs:w-auto">
                Watch Demo
              </Button>
            </div>
            <div className="flex items-center gap-4 text-sm text-muted-foreground">
              <span>✨ No credit card required</span>
              <span>⚡ 14-day free trial</span>
            </div>
          </div>
          <div className="relative h-[300px] lg:h-[400px] bg-gradient-to-br from-primary/10 to-secondary/10 rounded-lg">
            {/* Hero Image Placeholder */}
            <div className="absolute inset-0 flex items-center justify-center">
              <BarChart3 className="h-32 w-32 text-primary/30" />
            </div>
          </div>
        </div>
      </section>

      {/* Features Section */}
      <section id="features" className="container px-4 py-12 md:py-24">
        <div className="text-center mb-12">
          <h2 className="heading-responsive mb-4">Everything You Need to Manage Finances</h2>
          <p className="text-responsive-md text-muted-foreground max-w-2xl mx-auto">
            Powerful features designed specifically for small and medium businesses
          </p>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6 md:gap-8">
          {features.map((feature, index) => (
            <div
              key={index}
              className="flex flex-col p-6 bg-card border rounded-lg hover:shadow-lg transition-shadow"
            >
              <div className="h-12 w-12 rounded-lg bg-primary/10 flex items-center justify-center mb-4">
                {feature.icon}
              </div>
              <h3 className="text-xl font-semibold mb-2">{feature.title}</h3>
              <p className="text-muted-foreground">{feature.description}</p>
            </div>
          ))}
        </div>
      </section>

      {/* CTA Section */}
      <section className="container px-4 py-12 md:py-24">
        <div className="bg-primary/5 rounded-2xl p-8 md:p-12 text-center">
          <h2 className="heading-responsive mb-4">Ready to Take Control of Your Finances?</h2>
          <p className="text-responsive-md text-muted-foreground mb-8 max-w-2xl mx-auto">
            Join thousands of SMEs that trust FinEdge for their financial management
          </p>
          <Button size="lg" className="min-w-[200px]">
            Start Your Free Trial
          </Button>
        </div>
      </section>

      {/* Footer */}
      <footer className="border-t mt-auto">
        <div className="container py-8 md:py-12">
          <div className="grid grid-cols-2 md:grid-cols-4 gap-8">
            <div>
              <h4 className="font-semibold mb-4">Product</h4>
              <ul className="space-y-2 text-sm text-muted-foreground">
                <li><Link href="/features">Features</Link></li>
                <li><Link href="/pricing">Pricing</Link></li>
                <li><Link href="/demo">Demo</Link></li>
              </ul>
            </div>
            <div>
              <h4 className="font-semibold mb-4">Company</h4>
              <ul className="space-y-2 text-sm text-muted-foreground">
                <li><Link href="/about">About</Link></li>
                <li><Link href="/blog">Blog</Link></li>
                <li><Link href="/careers">Careers</Link></li>
              </ul>
            </div>
            <div>
              <h4 className="font-semibold mb-4">Resources</h4>
              <ul className="space-y-2 text-sm text-muted-foreground">
                <li><Link href="/help">Help Center</Link></li>
                <li><Link href="/guides">Guides</Link></li>
                <li><Link href="/api">API</Link></li>
              </ul>
            </div>
            <div>
              <h4 className="font-semibold mb-4">Legal</h4>
              <ul className="space-y-2 text-sm text-muted-foreground">
                <li><Link href="/privacy">Privacy</Link></li>
                <li><Link href="/terms">Terms</Link></li>
                <li><Link href="/security">Security</Link></li>
              </ul>
            </div>
          </div>
          <div className="mt-8 pt-8 border-t text-center text-sm text-muted-foreground">
            <p>&copy; {new Date().getFullYear()} FinEdge. All rights reserved.</p>
          </div>
        </div>
      </footer>
    </div>
  )
}

const features = [
  {
    icon: <TrendingUp className="h-6 w-6 text-primary" />,
    title: "Expense Tracking",
    description: "Easily track and categorize all business expenses in real-time"
  },
  {
    icon: <Shield className="h-6 w-6 text-primary" />,
    title: "Budget Management",
    description: "Set budgets and get alerts when you're approaching limits"
  },
  {
    icon: <Zap className="h-6 w-6 text-primary" />,
    title: "Fast Reporting",
    description: "Generate detailed financial reports with one click"
  },
  {
    icon: <BarChart3 className="h-6 w-6 text-primary" />,
    title: "Analytics Dashboard",
    description: "Visual insights into your business financial health"
  },
  {
    icon: <Users className="h-6 w-6 text-primary" />,
    title: "Multi-user Access",
    description: "Collaborate with team members and control permissions"
  },
  {
    icon: <ArrowRight className="h-6 w-6 text-primary" />,
    title: "Invoice Management",
    description: "Create, send, and track invoices effortlessly"
  }
]