import axios from 'axios'

export type SpendingPoint = { name: string; amount: number }
export type CategoryPoint = { name: string; value: number; color: string }
export type Transaction = { id: number; description: string; amount: number; date: string; category: string }

const api = axios.create({
  baseURL: process.env.NEXT_PUBLIC_API_URL || '',
  timeout: 4000,
})

// Fallback mock data used when API is unavailable
const MOCK_SPENDING: SpendingPoint[] = [
  { name: 'Jan', amount: 4500 },
  { name: 'Feb', amount: 5200 },
  { name: 'Mar', amount: 4800 },
  { name: 'Apr', amount: 6100 },
  { name: 'May', amount: 5500 },
  { name: 'Jun', amount: 5900 },
]

const MOCK_CATEGORIES: CategoryPoint[] = [
  { name: 'Operations', value: 35, color: '#3b82f6' },
  { name: 'Marketing', value: 25, color: '#ef4444' },
  { name: 'Payroll', value: 30, color: '#10b981' },
  { name: 'Other', value: 10, color: '#f59e0b' },
]

const MOCK_TRANSACTIONS: Transaction[] = [
  { id: 1, description: 'Office Supplies', amount: -450.0, date: '2024-01-15', category: 'Operations' },
  { id: 2, description: 'Client Payment', amount: 2500.0, date: '2024-01-14', category: 'Revenue' },
  { id: 3, description: 'Software Subscription', amount: -99.99, date: '2024-01-13', category: 'Tech' },
  { id: 4, description: 'Marketing Campaign', amount: -1200.0, date: '2024-01-12', category: 'Marketing' },
  { id: 5, description: 'Consulting Fee', amount: -800.0, date: '2024-01-11', category: 'Services' },
]

async function safeGet<T>(url: string, fallback: T): Promise<{ data: T; source: 'api' | 'mock' }> {
  try {
    const res = await api.get<T>(url)
    if (res && res.data) return { data: res.data, source: 'api' }
    return { data: fallback, source: 'mock' }
  } catch (err) {
    // Network error or backend down — return fallback mock
    return { data: fallback, source: 'mock' }
  }
}

export async function fetchSpending() {
  return safeGet<SpendingPoint[]>('/api/dashboard/spending', MOCK_SPENDING)
}

export async function fetchCategories() {
  return safeGet<CategoryPoint[]>('/api/dashboard/categories', MOCK_CATEGORIES)
}

export async function fetchTransactions() {
  return safeGet<Transaction[]>('/api/dashboard/transactions', MOCK_TRANSACTIONS)
}

export { MOCK_SPENDING, MOCK_CATEGORIES, MOCK_TRANSACTIONS }
