# NASAFLIX Rust Worker (`workers-rs` / WebAssembly)

Ultra-fast Cloudflare Worker written in Rust (`wasm32-unknown-unknown`).

## Endpoints
- `GET /api/health` — service status & route list
- `GET /api/servers/:type/:tmdbId?s=1&e=1&imdb=tt...` — dynamic list of all 27 NASAFLIX embed servers
- `GET /api/subtitles/:type/:imdbId?s=1&e=1&tmdb=...` — aggregates **OpenSubtitles v3** + **`sub.vdrk.site`** with CORS
- `GET /api/tmdb/:path` — edge-cached TMDB proxy keeping `TMDB_API_KEY` private

## Deploy (from PC or GitHub Actions)
```bash
cd rust-worker
wrangler secret put TMDB_API_KEY
wrangler deploy
```

> Note: `rustc`, `cargo`, `worker-build`, and `wrangler` were not installed in the local Android environment, so this worker is ready to build & deploy via GitHub Actions (`.github/workflows/deploy-rust-worker.yml`) or any Linux/Windows/macOS machine with Rust + Wrangler.
