import { NextResponse } from 'next/server'
import type { NextRequest } from 'next/server'
import crypto from 'crypto'

type User = { id: string; email: string; name: string; company?: string; role: string }

function signPayload(payload: string) {
  const secret = process.env.AUTH_SECRET || 'dev_change_me'
  return crypto.createHmac('sha256', secret).update(payload).digest('hex')
}

export async function POST(req: NextRequest) {
  try {
    const body = await req.json()
    const { email, password } = body

    // Demo credential check - replace with real verification
    if (email === 'demo@finedge.com' && password === 'demo123') {
      const user: User = {
        id: '1',
        email,
        name: 'John Doe',
        company: 'FinEdge Demo Corp',
        role: 'admin',
      }

      const payload = Buffer.from(JSON.stringify(user)).toString('base64')
      const sig = signPayload(payload)
      const cookieValue = `${payload}.${sig}`

      const res = NextResponse.json({ user })
      // Set HttpOnly, secure cookie (secure only in production)
      res.cookies.set({
        name: 'finedge_session',
        value: cookieValue,
        httpOnly: true,
        secure: process.env.NODE_ENV === 'production',
        sameSite: 'lax',
        path: '/',
        maxAge: 60 * 60 * 24 * 7, // 7 days
      })

      return res
    }

    return NextResponse.json({ error: 'Invalid credentials' }, { status: 401 })
  } catch (err) {
    return NextResponse.json({ error: 'Bad request' }, { status: 400 })
  }
}
