# 开发文档

## 1. 项目概览

小柿子记账是一个基于 Tauri v2 的跨平台应用：前端 React + TypeScript（Vite），后端 Rust（SQLite、本地 AI、云同步能力）。

## 2. 环境准备

### 2.1 必需软件

- Node.js + npm（用于前端与 Tauri CLI）
- Rust toolchain（rustc/cargo）
- macOS：安装 Xcode（iOS/Simulator 开发需要）

### 2.2 安装依赖

```bash
npm install
```

## 3. 目录结构

### 3.1 前端（src/）

- `src/pages`：页面路由入口
- `src/components`：可复用组件（布局/UI/业务组件）
- `src/lib/store`：Zustand 状态管理
- `src/lib/api`：调用后端命令的封装
- `src/types`：共享类型

### 3.2 后端（src-tauri/src/）

- `commands`：对前端暴露的 Tauri commands
- `services`：业务逻辑层
- `repositories`：数据访问层
- `database`：SQLite 连接与 schema
- `models`：模型定义
- `ai`：本地 NLP/OCR 等能力
- `cloud`：云同步相关

## 4. 日常开发

### 4.1 前端单独开发（仅浏览器）

```bash
npm run dev
```

### 4.2 桌面端开发（Tauri Shell）

```bash
npm run tauri dev
```

### 4.3 基线检查（提交前）

```bash
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

## 5. 前后端数据流约定

推荐数据流：

- 页面/组件（React） → Store（Zustand） → API 包装（`src/lib/api/*`）→ `invoke` → Rust command（`src-tauri/src/commands/*`）→ service → repository → SQLite/外部服务

用户可见字符串默认使用中文。

## 6. 代码风格

- TypeScript：严格类型，避免 `any`
- 格式化：遵循 `.prettierrc.json`（双引号、分号）
- 文件命名：前端文件用 kebab-case（如 `transaction-page.tsx`），React 导出用 PascalCase
- Rust：遵循 rustfmt，模块/函数使用 snake_case

## 7. 响应式与多端适配

当前布局建议按断点自适应：

- `md` 及以上：侧边栏常驻（适合桌面/平板）
- `md` 以下：底部导航（适合手机/iOS）

相关组件位于 `src/components/layout/`。

