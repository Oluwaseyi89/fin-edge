import { NextResponse } from 'next/server'
import type { NextRequest } from 'next/server'

// Protect client dashboard routes and API dashboard endpoints.
// This middleware checks for the presence of the `finedge_session` cookie
// (set by the server on login). If absent, redirect to `/login`.

const PROTECTED_PATHS = ['/dashboard']

export function middleware(request: NextRequest) {
  const { nextUrl, cookies } = request
  const pathname = nextUrl.pathname

  // If the request is for a protected path
  if (PROTECTED_PATHS.some(p => pathname === p || pathname.startsWith(p + '/'))) {
    const userCookie = cookies.get('finedge_session')
    if (!userCookie) {
      const loginUrl = new URL('/login', request.url)
      // preserve return path
      loginUrl.searchParams.set('redirect', pathname)
      return NextResponse.redirect(loginUrl)
    }
  }

  return NextResponse.next()
}

export const config = {
  matcher: ['/dashboard/:path*'],
}
