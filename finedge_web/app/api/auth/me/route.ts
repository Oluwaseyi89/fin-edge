import { NextResponse } from 'next/server'
import type { NextRequest } from 'next/server'
import crypto from 'crypto'

function signPayload(payload: string) {
  const secret = process.env.AUTH_SECRET || 'dev_change_me'
  return crypto.createHmac('sha256', secret).update(payload).digest('hex')
}

export async function GET(req: NextRequest) {
  const cookie = req.cookies.get('finedge_session')
  if (!cookie) {
    return NextResponse.json({ error: 'Not authenticated' }, { status: 401 })
  }

  const parts = cookie.split('.')
  if (parts.length !== 2) {
    return NextResponse.json({ error: 'Invalid session' }, { status: 401 })
  }

  const [payloadB64, sig] = parts
  const expected = signPayload(payloadB64)
  if (!crypto.timingSafeEqual(Buffer.from(sig), Buffer.from(expected))) {
    return NextResponse.json({ error: 'Invalid signature' }, { status: 401 })
  }

  try {
    const json = Buffer.from(payloadB64, 'base64').toString('utf8')
    const user = JSON.parse(json)
    return NextResponse.json({ user })
  } catch (e) {
    return NextResponse.json({ error: 'Invalid session payload' }, { status: 401 })
  }
}
