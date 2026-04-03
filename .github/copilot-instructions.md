# Project Guidelines

## Code Style
- TypeScript strict mode enabled; prefer explicit types over `any`
- Tailwind CSS with `cn()` utility for safe class merging (see [src/lib/utils/cn.ts](../src/lib/utils/cn.ts))
- All user-facing text in Chinese; error messages and form labels localized
- Component naming: kebab-case files, PascalCase exports

## Architecture
Tauri v2 desktop app with React frontend and Rust backend. Data flows: React → Zustand store → Tauri invoke → Rust service → SQLite repository.

See [docs/tauri-development-plan.md](../docs/tauri-development-plan.md) for technology choices and architecture diagrams.

## Build and Test
- `npm install` — Install dependencies
- `npm run dev` — Start Vite dev server
- `npm run build` — TypeScript check + production build
- `npm run tauri dev` — Full app development (frontend + backend)
- `cargo check --manifest-path src-tauri/Cargo.toml` — Verify Rust compilation

## Conventions
- Dates: ISO 8601 (RFC 3339) for serialization; use `DateTime<Utc>` in Rust
- Accounts: Default to 现金, 银行卡, 微信, 支付宝 (configurable in settings)
- Categories: `kind` field distinguishes "expense" vs "income"
- Soft deletes: `deleted_at` field on transactions; filter `WHERE deleted_at IS NULL`
- UUIDs: Each transaction has `uid` for cloud sync idempotency
- Error handling: Rust errors convert to strings for Tauri; frontend uses `extractErrorMessage()` (see [src/lib/error-utils.ts](../src/lib/error-utils.ts))
- Forms: React Hook Form + Zod validation with Chinese error messages</content>