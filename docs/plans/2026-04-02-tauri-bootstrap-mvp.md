# XiaoShiZi Bookkeeping MVP Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build the first executable Tauri v2 bookkeeping MVP from an empty repository, including a runnable desktop shell, SQLite-backed transaction storage, and a minimal React UI for listing and creating transactions.

**Architecture:** Use Tauri v2 with a React + TypeScript frontend and a Rust backend. Keep the Rust side layered into database, models, repositories, services, and commands. Keep frontend state light with Zustand and invoke Tauri commands through a thin API wrapper.

**Tech Stack:** Tauri v2, React, TypeScript, Vite, Tailwind CSS, React Router, Zustand, rusqlite, serde, chrono, anyhow, thiserror, tracing

---

### Task 1: Normalize scaffold and project configuration

**Files:**
- Modify: `package.json`
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/tauri.conf.json`
- Create: `tailwind.config.js`
- Create: `postcss.config.js`
- Modify: `vite.config.ts`
- Create: `.eslintrc.cjs`
- Create: `.prettierrc.json`

**Steps:**
1. Rename the generated app to `xiaoshizhi-bookkeeping` and align Tauri identifiers.
2. Add frontend dependencies required by the development plan and MVP.
3. Add Rust dependencies for database, time handling, logging, and errors.
4. Enable Tailwind scanning and Vite alias support.
5. Add formatting and linting baseline config.

### Task 2: Create frontend structure and design system baseline

**Files:**
- Create: `src/components/README.md`
- Create: `src/components/custom/README.md`
- Create: `src/components/layout/*`
- Create: `src/components/transaction/*`
- Create: `src/components/ui/*`
- Create: `src/pages/*`
- Create: `src/lib/api/*`
- Create: `src/lib/store/*`
- Create: `src/lib/utils/*`
- Create: `src/types/*`
- Modify: `src/main.tsx`
- Modify: `src/App.tsx`
- Create: `src/index.css`

**Steps:**
1. Create the directory tree requested by the plan and add minimal README files where useful.
2. Add shared utility helpers and typed API wrappers.
3. Add routing, layout, home page, transaction list, and add-transaction dialog/form.
4. Replace the default template styles with a bookkeeping-oriented UI shell.

### Task 3: Implement Rust core bookkeeping flow

**Files:**
- Create: `src-tauri/src/error.rs`
- Create: `src-tauri/src/database/*`
- Create: `src-tauri/src/models/*`
- Create: `src-tauri/src/repositories/*`
- Create: `src-tauri/src/services/*`
- Create: `src-tauri/src/commands/*`
- Create: `src-tauri/src/cloud/*`
- Create: `src-tauri/src/ai/*`
- Modify: `src-tauri/src/lib.rs`

**Steps:**
1. Create app state and SQLite database initialization logic.
2. Define transaction and category models plus input DTOs.
3. Implement transaction repository CRUD and seed categories.
4. Implement services and Tauri commands for listing, creating, deleting, and loading categories.
5. Keep cloud and AI modules as placeholders so the planned structure exists without blocking MVP.

### Task 4: Connect frontend to backend

**Files:**
- Modify: `src/lib/api/*`
- Modify: `src/lib/store/*`
- Modify: `src/pages/home/*`
- Modify: `src/components/transaction/*`

**Steps:**
1. Implement Zustand store for transactions and categories.
2. Load initial data on app startup.
3. Submit new transactions through Tauri commands and refresh the list.
4. Handle loading and error states in UI.

### Task 5: Verify the MVP

**Files:**
- Modify: `README.md`

**Steps:**
1. Install npm dependencies.
2. Run frontend production build.
3. Run Rust check for the Tauri backend.
4. Fix any issues surfaced by TypeScript or Rust.
5. Document the current scope and remaining plan phases.
