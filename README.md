# XiaoShiZi Bookkeeping

Tauri v2 desktop bookkeeping MVP built from the development plan in `docs/development-plan-v3-tauri.md`.

## Current Scope

- React + TypeScript + Vite desktop shell
- Rust + SQLite local transaction storage
- Default categories seeded on first launch
- Create, list, and delete transactions from the desktop UI

## Development

```bash
npm install
npm run tauri dev
```

## Build Checks

```bash
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
```
