# FinEdge Service (Axum)

Minimal Axum backend for FinEdge demo. Provides auth endpoints and dashboard data with mock fallbacks.

Environment:
- `AUTH_SECRET` — HMAC secret used to sign JWTs (set a strong secret in production).
- `HOST` — bind address (default 127.0.0.1)
- `PORT` — port (default 4000)

Run:

```bash
cd finedge_service
cargo run --release
```
