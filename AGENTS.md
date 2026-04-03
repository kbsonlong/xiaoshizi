# Repository Guidelines

## Project Structure & Module Organization
This repository is a Tauri v2 desktop app with a React frontend and Rust backend. Frontend code lives in `src/`: pages in `src/pages`, reusable UI in `src/components`, state and API wrappers in `src/lib`, and shared types in `src/types`. Static assets are split between `public/` and `src/assets/`. Native code lives in `src-tauri/src/`, organized by `commands`, `services`, `repositories`, `models`, `database`, `ai`, and `cloud`. Planning notes and architecture docs live in `docs/`.

## Build, Test, and Development Commands
- `npm install`: install Node dependencies.
- `npm run dev`: start the Vite frontend only.
- `npm run tauri dev`: run the full desktop app with the Tauri shell.
- `npm run build`: run TypeScript checks and produce the frontend build in `dist/`.
- `cargo check --manifest-path src-tauri/Cargo.toml`: verify Rust compilation.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run Rust unit tests, including the `nlp_engine` tests.

## Coding Style & Naming Conventions
Use TypeScript strict-mode patterns and avoid `any`. Follow Prettier defaults from `.prettierrc.json`: semicolons enabled and double quotes. Keep frontend files in kebab-case such as `transaction-page.tsx`, with PascalCase React exports. Prefer the existing data flow: React page/component -> Zustand store -> Tauri `invoke` API -> Rust command/service/repository. Keep user-facing strings in Chinese. Rust code should follow standard `rustfmt` formatting and idiomatic `snake_case` module/function names.

## Testing Guidelines
There is no frontend test runner configured yet, so rely on `npm run build` as the baseline frontend check. Add Rust unit tests close to the code under test using `#[cfg(test)] mod tests`, following the pattern in `src-tauri/src/ai/nlp_engine.rs`. For behavioral changes, run both `npm run build` and `cargo test --manifest-path src-tauri/Cargo.toml` before opening a PR.

## Commit & Pull Request Guidelines
Recent history uses Conventional Commit style such as `feat: add cloud sync functionality` and `feat: implement OCR functionality`. Keep commits focused and use prefixes like `feat:`, `fix:`, or `refactor:`. Pull requests should describe the user-visible change, list validation steps, link related issues or plan docs, and include screenshots for UI changes in `src/`.

## Configuration & Safety Notes
Do not commit local databases, generated builds, or secrets. Review changes to `src-tauri/tauri.conf.json`, cloud sync code, and AI settings carefully because they affect desktop capabilities and external integrations.
