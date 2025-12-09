Rust scaffold for converting the Python webapp to Rust (Actix-web).

Quick start

- Ensure you have Rust + Cargo installed: https://rustup.rs/
- From the repo root run:

```bash
cd src/rust-app
cargo run
```

This starts a server on `http://127.0.0.1:8080` with two sample endpoints:
- `GET /health` — returns JSON `{ "status": "ok" }`
- `GET /hello` — returns a simple text response

Notes on migration

- Use `actix-web` and `serde` for route handlers and JSON serialization.
- Place business logic into modules inside `src/` and add unit/integration tests in `tests/`.
- To serve static files (like the original `weather.json`) either copy them into a new `assets/` directory or implement a static-files endpoint with `actix-files`.

Next steps (suggested)
- Implement route handlers that match the Python endpoints.
- Add `actix-files` if you need to serve existing static JSON files.
- Add more tests and CI integration.
