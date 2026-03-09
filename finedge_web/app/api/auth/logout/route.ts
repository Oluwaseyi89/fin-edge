import { NextResponse } from 'next/server'
import type { NextRequest } from 'next/server'

export async function POST(req: NextRequest) {
  const res = NextResponse.json({ ok: true })
  // Clear cookie
  res.cookies.set({ name: 'finedge_session', value: '', path: '/', maxAge: 0 })
  return res
}
