# LinkWarden 🔗

> Self-hosted URL shortener with click tracking — built in Rust.

## Features
- **Shorten URLs** — auto-generate or custom short codes
- **Click tracking** — count + timestamp every redirect
- **Persistent** — sled embedded DB, zero config
- **Fast** — Rust + Actix-web

## Quick Start

```bash
cargo run
# Starting on http://0.0.0.0:8080

# Shorten
curl -X POST http://localhost:8080/shorten \
  -H "Content-Type: application/json" \
  -d '{"url": "https://example.com/very-long-url"}'

# Open in browser
curl -L http://localhost:8080/aB3xK9q

# Stats
curl http://localhost:8080/stats/aB3xK9q

# Custom short code
curl -X POST http://localhost:8080/shorten \
  -H "Content-Type: application/json" \
  -d '{"url": "https://example.com", "custom": "my-link"}'
```

## API

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/shorten` | Create short link |
| `GET` | `/{short}` | Redirect to original |
| `GET` | `/stats/{short}` | Click count + metadata |
| `GET` | `/` | Health + API info |
