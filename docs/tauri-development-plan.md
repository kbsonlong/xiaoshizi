# 小柿子记账 - Tauri 技术方案 v1.0

> **项目名称**: 小柿子记账 (XiaoShiZi Bookkeeping)
> **技术框架**: Tauri + Rust + React
> **创建日期**: 2026-04-02
> **架构参考**: 学习 BeeCount 设计思想（仅学习架构，零源代码使用）

---

## 📋 目录

- [1. 为什么选择 Tauri](#1-为什么选择-tauri)
- [2. 技术栈对比](#2-技术栈对比)
- [3. 整体架构](#3-整体架构)
- [4. 技术栈确认](#4-技术栈确认)
- [5. 开发阶段规划](#5-开发阶段规划)
- [6. Phase 1: 项目初始化](#6-phase-1-项目初始化)
- [7. Phase 2: Rust 后端核心](#7-phase-2-rust-后端核心)
- [8. Phase 3: React 前端开发](#8-phase-3-react-前端开发)
- [9. Phase 4: AI能力包](#9-phase-4-ai能力包)
- [10. Phase 5: 测试与部署](#10-phase-5-测试与部署)
- [11. 里程碑与时间线](#11-里程碑与时间线)

---

## 1. 为什么选择 Tauri

### 1.1 Tauri vs Flutter

```
┌─────────────────────────────────────────────────────────────┐
│                    Tauri vs Flutter                          │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Tauri                                                      │
│  ├─ 轻量级      打包体积 <10MB (Flutter >50MB)              │
│  ├─ Web技术     前端使用 HTML/CSS/JS (学习成本低)            │
│  ├─ Rust后端    高性能、内存安全、类型安全                   │
│  ├─ 原生性能    WebView + Rust，性能接近原生                 │
│  └─ 安全性      Rust 内存安全，减少崩溃                     │
│                                                             │
│  Flutter                                                     │
│  ├─ 重量级      打包体积大                                  │
│  ├─ Dart语言   需要学习新语言                               │
│  ├─ 自绘引擎    Skia 渲染，性能好但体积大                   │
│  └─ 生态成熟    包丰富，但学习曲线陡峭                       │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

### 1.2 Tauri 核心优势

| 优势 | 说明 |
|------|------|
| **轻量级** | 打包体积小（<10MB vs Flutter >50MB） |
| **Web技术** | 使用熟悉的前端技术栈 |
| **Rust后端** | 高性能、内存安全 |
| **安全性** | Rust 内存安全保证 |
| **跨平台** | 支持 Windows/macOS/Linux/Android/iOS |
| **学习成本低** | 前端使用熟悉的 Web 技术 |

### 1.3 技术架构

```
┌─────────────────────────────────────────────────────────────┐
│                    Tauri 架构                                │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │                 Frontend (React)                     │   │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐    │   │
│  │  │  React 18 │  │ Tailwind  │  │ shadcn/ui  │    │   │
│  │  └────────────┘  └────────────┘  └────────────┘    │   │
│  └─────────────────────────────────────────────────────┘   │
│                          ↕ Tauri API                        │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              Backend (Rust)                          │   │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐    │   │
│  │  │  SQLite   │  │   Cloud    │  │  AI Engine │    │   │
│  │  │(rusqlite) │  │   Sync     │  │   (ONNX)   │    │   │
│  │  └────────────┘  └────────────┘  └────────────┘    │   │
│  └─────────────────────────────────────────────────────┘   │
│                          ↕                                  │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              Native Platform                         │   │
│  │         (Windows/macOS/Linux/Mobile)                 │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. 技术栈对比

### 2.1 完整对比

| 层级 | Flutter 方案 | Tauri 方案 | 优势 |
|------|-------------|-----------|------|
| **前端** | Dart + Flutter | React + TypeScript + HTML/CSS | Tauri 使用熟悉的 Web 技术 |
| **后端** | Dart (Isolate) | Rust | Rust 性能更强，内存安全 |
| **数据库** | drift (Dart) | rusqlite (Rust) | Rust 更高效 |
| **包体积** | >50MB | <10MB | Tauri 更轻量 |
| **学习成本** | 高 (需学 Dart) | 低 (Web + Rust基础) | Tauri 更易上手 |
| **性能** | 60fps 自绘 | 60fps WebView | 相当 |
| **安全性** | Dart 类型系统 | Rust 内存安全 | Rust 更安全 |
| **移动端** | 完善 | Tauri Mobile (Beta) | Flutter 更成熟 |

### 2.2 为什么选择 Tauri

```
✅ 轻量级
   - 打包体积小
   - 资源占用少
   - 启动速度快

✅ Web 技术栈
   - 前端: React (熟悉)
   - 样式: Tailwind CSS (流行)
   - 组件: shadcn/ui (美观)

✅ Rust 后端
   - 高性能
   - 内存安全
   - 类型安全
   - 生态丰富

✅ 学习成本低
   - 前端使用熟悉的 Web 技术
   - Rust 有优秀的文档和社区
   - Tauri API 简单易用
```

---

## 3. 整体架构

### 3.1 分层架构

```
┌─────────────────────────────────────────────────────────────┐
│                    Presentation Layer                       │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Frontend (React + TypeScript + Tailwind)            │   │
│  │  - Pages (路由页面)                                   │   │
│  │  - Components (UI组件)                                │   │
│  │  - State (Zustand)                                    │   │
│  │  - API (Tauri Invoke)                                │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│                    API Layer                                │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Tauri Commands (Rust)                               │   │
│  │  - transaction_commands (记账命令)                    │   │
│  │  - cloud_commands (云同步命令)                         │   │
│  │  - ai_commands (AI命令)                               │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│                    Business Layer                           │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Rust Services                                        │   │
│  │  - TransactionService (记账服务)                      │   │
│  │  - CloudSyncService (云同步服务)                       │   │
│  │  - AIService (AI服务)                                 │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│                    Data Layer                               │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Rust Data Access                                    │   │
│  │  - Repository (仓储)                                 │   │
│  │  - SQLite (rusqlite)                                 │   │
│  │  - S3 Client (rust-s3)                               │   │
│  │  - ONNX Runtime (ort)                                │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 数据流

```
┌─────────────────────────────────────────────────────────────┐
│                                                                 │
│    ┌─────────┐     ┌─────────┐     ┌─────────┐     ┌───────┐│
│    │   UI    │────▶│ Tauri   │────▶│ Service │────▶│ Repo  ││
│    │(React)  │◀────│ Command │◀────│         │◀────│       ││
│    └─────────┘     └─────────┘     └─────────┘     └───────┘│
│        ▲                                                   ││
│        │                                                   ▼│
│    User Action                                     ┌──────────┐│
│                                                    │  SQLite  ││
│                                                    │ (Rust)   ││
│                                                    └──────────┘│
│                                                          │   │
│                                                          ▼   │
│                                                    ┌──────────┐│
│                                                    │CloudSync ││
│                                                    │ Service  ││
│                                                    └──────────┘│
│                                                          │   │
│                                                   后台自动同步  │
│                                                                 │
└─────────────────────────────────────────────────────────────┘
```

---

## 4. 技术栈确认

### 4.1 前端技术栈

| 类别 | 技术选型 | 版本 | 用途 |
|------|----------|------|------|
| **框架** | React | 18+ | UI框架 |
| **语言** | TypeScript | 5+ | 类型安全 |
| **构建工具** | Vite | 5+ | 快速构建 |
| **CSS框架** | Tailwind CSS | 3+ | 样式 |
| **组件库** | shadcn/ui | latest | UI组件 |
| **状态管理** | Zustand | 4+ | 轻量状态 |
| **路由** | React Router | 6+ | 页面路由 |
| **表单** | React Hook Form | 7+ | 表单管理 |
| **图表** | Recharts | 2+ | 数据可视化 |
| **Tauri API** | @tauri-apps/api | 1+ | 前后端通信 |

### 4.2 后端技术栈 (Rust)

| 类别 | 技术选型 | 版本 | 用途 |
|------|----------|------|------|
| **语言** | Rust | 1.75+ | 后端语言 |
| **运行时** | Tokio | 1+ | 异步运行时 |
| **Web框架** | Tauri | 1+ | 应用框架 |
| **数据库** | rusqlite | 0.30+ | SQLite |
| **云存储** | rust-s3 | 0.33+ | S3协议 |
| **AI推理** | ort (ONNX Runtime) | 1+ | ONNX模型 |
| **序列化** | serde | 1+ | JSON序列化 |
| **异步** | tokio | 1+ | 异步运行时 |
| **错误处理** | anyhow | 1+ | 错误处理 |
| **日志** | tracing | 0.1+ | 日志系统 |

### 4.3 开发工具

| 工具 | 用途 |
|------|------|
| **VS Code** | IDE |
| **rust-analyzer** | Rust 语言服务器 |
| **ESLint** | 前端代码检查 |
| **Prettier** | 代码格式化 |
| **Git** | 版本控制 |

---

## 5. 开发阶段规划

### 5.1 阶段概览

```
┌─────────────────────────────────────────────────────────────┐
│                    开发阶段总览                              │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Phase 1: 项目初始化         (Week 1)                       │
│  ├─ Tauri 项目脚手架                                     │
│  ├─ 前后端目录结构                                        │
│  └─ 基础配置                                               │
│                                                             │
│  Phase 2: Rust 后端核心      (Week 2-3)                     │
│  ├─ 数据库层 (rusqlite)                                   │
│  ├─ 仓储层 (Repository)                                    │
│  ├─ 服务层 (Service)                                       │
│  ├─ Tauri Commands (API)                                   │
│  └─ 云同步 (S3/R2)                                         │
│                                                             │
│  Phase 3: React 前端开发     (Week 4-5)                     │
│  ├─ UI组件 (shadcn/ui)                                     │
│  ├─ 页面开发                                                │
│  ├─ 状态管理 (Zustand)                                     │
│  └─ Tauri API 调用                                         │
│                                                             │
│  Phase 4: AI能力包          (Week 6-7)                     │
│  ├─ ONNX Runtime 集成                                     │
│  ├─ NLP 模型推理                                           │
│  └─ OCR 模型推理                                           │
│                                                             │
│  Phase 5: 测试与部署        (Week 8)                       │
│  ├─ 单元测试                                               │
│  ├─ 集成测试                                               │
│  └─ 构建部署                                               │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 6. Phase 1: 项目初始化

**时间**: Week 1 (3-5天)
**目标**: 搭建 Tauri 项目脚手架

### 6.1 任务清单

#### Task 1.1: 创建 Tauri 项目

```bash
# 使用 npm 创建 Tauri 项目
npm create tauri-app@latest

# 选择:
# - Project name: xiaoshizhi-bookkeeping
# - Frontend: React + TypeScript + Vite
# - UI Template: TypeScript
```

**验收标准**:
- [ ] Tauri 项目可运行
- [ ] 支持 Windows/macOS/Linux
- [ ] 前后端通信正常

---

#### Task 1.2: 搭建目录结构

```
xiaoshizhi-bookkeeping/
├── src/                                    # 前端 (React + TS)
│   ├── components/                        # UI组件
│   │   ├── ui/                            # shadcn/ui 组件
│   │   └── custom/                        # 自定义组件
│   ├── pages/                             # 页面
│   │   ├── home/
│   │   ├── transaction/
│   │   ├── statistics/
│   │   └── settings/
│   ├── lib/                               # 工具库
│   │   ├── api/                           # Tauri API 封装
│   │   ├── store/                         # Zustand Store
│   │   └── utils/                         # 工具函数
│   ├── types/                             # TypeScript 类型
│   ├── App.tsx
│   └── main.tsx
│
├── src-tauri/                             # 后端 (Rust)
│   ├── src/
│   │   ├── commands/                      # Tauri Commands
│   │   ├── services/                       # 业务逻辑
│   │   ├── repositories/                   # 数据访问
│   │   ├── models/                         # 数据模型
│   │   ├── database/                       # 数据库
│   │   ├── cloud/                          # 云同步
│   │   ├── ai/                             # AI能力
│   │   └── lib.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── package.json
├── tsconfig.json
├── tailwind.config.js
└── vite.config.ts
```

**验收标准**:
- [ ] 目录结构清晰
- [ ] 前后端分离
- [ ] 每个目录有 README.md

---

#### Task 1.3: 配置前端依赖

**文件**: `package.json`

```json
{
  "name": "xiaoshizhi-bookkeeping",
  "version": "1.0.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "tauri": "tauri"
  },
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "@tauri-apps/api": "^1.5.0",
    "zustand": "^4.4.0",
    "react-router-dom": "^6.20.0",
    "react-hook-form": "^7.48.0",
    "recharts": "^2.10.0",
    "date-fns": "^3.0.0",
    "clsx": "^2.0.0",
    "tailwind-merge": "^2.0.0"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^1.5.0",
    "@types/react": "^18.2.0",
    "@types/react-dom": "^18.2.0",
    "@vitejs/plugin-react": "^4.2.0",
    "typescript": "^5.3.0",
    "vite": "^5.0.0",
    "tailwindcss": "^3.3.0",
    "autoprefixer": "^10.4.0",
    "postcss": "^8.4.0",
    "eslint": "^8.55.0",
    "prettier": "^3.1.0"
  }
}
```

---

#### Task 1.4: 配置后端依赖

**文件**: `src-tauri/Cargo.toml`

```toml
[package]
name = "xiaoshizhi-bookkeeping"
version = "1.0.0"
edition = "2021"

[dependencies]
tauri = { version = "1.5", features = ["shell-open"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1", features = ["full"] }
anyhow = "1.0"
thiserror = "1.0"

# 数据库
rusqlite = { version = "0.30", features = ["bundled"] }

# 云同步
rust-s3 = "0.33"

# AI 推理
ort = "1.0"

# 日志
tracing = "0.1"
tracing-subscriber = "0.3"

[build-dependencies]
tauri-build = { version = "1.5", features = [] }
```

---

### 6.2 交付物

| 交付物 | 说明 |
|--------|------|
| Tauri 项目 | 可运行的空项目 |
| 目录结构 | 前后端分离 |
| 配置文件 | package.json, Cargo.toml |
| 样式系统 | Tailwind CSS |

---

## 7. Phase 2: Rust 后端核心

**时间**: Week 2-3 (7-10天)
**目标**: 实现后端核心功能

### 7.1 数据库层

#### Task 2.1: 数据库连接

**文件**: `src-tauri/src/database/connection.rs`

```rust
use rusqlite::{Connection, Result};
use std::path::PathBuf;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        Ok(Database { conn })
    }

    pub fn init_schema(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS transactions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                amount REAL NOT NULL,
                date INTEGER NOT NULL,
                category TEXT NOT NULL,
                account TEXT NOT NULL,
                transaction_type TEXT NOT NULL,
                notes TEXT,
                synced INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL
            )",
            [],
        )?;

        Ok(())
    }
}
```

---

### 7.2 仓储层

#### Task 2.2: Transaction Repository

**文件**: `src-tauri/src/repositories/transaction_repository.rs`

```rust
use crate::models::Transaction;
use crate::database::Database;
use anyhow::Result;

pub struct TransactionRepository {
    db: Database,
}

impl TransactionRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn create(&self, transaction: Transaction) -> Result<Transaction> {
        // 插入数据库
        // ...
        Ok(transaction)
    }

    pub fn get_all(&self) -> Result<Vec<Transaction>> {
        // 查询所有交易
        // ...
        Ok(vec![])
    }
}
```

---

### 7.3 Tauri Commands

#### Task 2.3: 定义 Commands

**文件**: `src-tauri/src/commands/transaction.rs`

```rust
use crate::models::Transaction;
use crate::services::TransactionService;
use tauri::State;

#[tauri::command]
pub async fn create_transaction(
    transaction: Transaction,
    service: State<'_, TransactionService>,
) -> Result<Transaction, String> {
    service
        .create(transaction)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_all_transactions(
    service: State<'_, TransactionService>,
) -> Result<Vec<Transaction>, String> {
    service
        .get_all()
        .map_err(|e| e.to_string())
}
```

---

### 7.4 云同步 (S3/R2)

#### Task 2.4: S3 Client

**文件**: `src-tauri/src/cloud/s3_client.rs`

```rust
use rust_s3::bucket::Bucket;
use rust_s3::credentials::Credentials;
use anyhow::Result;

pub struct S3Client {
    bucket: Bucket,
}

impl S3Client {
    pub fn new_cloudflare_r2(
        account_id: String,
        access_key: String,
        secret_key: String,
        bucket_name: String,
    ) -> Self {
        let credentials = Credentials::new(
            access_key,
            secret_key,
            None,
            None,
            None
        );

        let bucket = Bucket::new(
            &bucket_name,
            "auto".parse().unwrap(),
            credentials,
        ).unwrap().with_path_style();

        S3Client { bucket }
    }

    pub async fn upload(&self, path: &str, data: Vec<u8>) -> Result<String> {
        // 上传到 S3
        Ok(path.to_string())
    }
}
```

---

### 7.5 交付物

| 交付物 | 说明 |
|--------|------|
| 数据库层 | rusqlite 数据库 |
| 仓储层 | Repository 实现 |
| 服务层 | Service 实现 |
| Tauri Commands | 前后端通信接口 |
| 云同步 | S3/R2 集成 |

---

## 8. Phase 3: React 前端开发

**时间**: Week 4-5 (7-10天)
**目标**: 实现 React 前端界面

### 8.1 UI 组件

#### Task 3.1: 安装 shadcn/ui

```bash
# 安装 shadcn/ui
npx shadcn-ui@latest init

# 选择组件
npx shadcn-ui@latest add button
npx shadcn-ui@latest add input
npx shadcn-ui@latest add card
```

---

#### Task 3.2: 创建布局

**文件**: `src/components/layout/app-layout.tsx`

```tsx
import { Outlet } from 'react-router-dom';

export function AppLayout() {
  return (
    <div className="min-h-screen bg-background">
      <Sidebar />
      <div className="lg:pl-64">
        <Header />
        <main className="p-6">
          <Outlet />
        </main>
      </div>
    </div>
  );
}
```

---

### 8.2 状态管理

#### Task 3.3: Zustand Store

**文件**: `src/lib/store/transaction-store.ts`

```ts
import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/tauri';

interface TransactionStore {
  transactions: Transaction[];
  loading: boolean;
  fetchTransactions: () => Promise<void>;
  addTransaction: (transaction: Transaction) => Promise<void>;
}

export const useTransactionStore = create<TransactionStore>((set) => ({
  transactions: [],
  loading: false,

  fetchTransactions: async () => {
    set({ loading: true });
    try {
      const transactions = await invoke<Transaction[]>('get_all_transactions');
      set({ transactions, loading: false });
    } catch (error) {
      console.error(error);
      set({ loading: false });
    }
  },

  addTransaction: async (transaction) => {
    try {
      const newTransaction = await invoke<Transaction>('create_transaction', {
        transaction,
      });
      set((state) => ({
        transactions: [newTransaction, ...state.transactions],
      }));
    } catch (error) {
      console.error(error);
    }
  },
}));
```

---

### 8.3 交付物

| 交付物 | 说明 |
|--------|------|
| UI组件 | shadcn/ui 组件 |
| 页面 | 完整的记账页面 |
| 状态管理 | Zustand Store |
| API封装 | Tauri API |

---

## 9. Phase 4: AI能力包

**时间**: Week 6-7 (7-10天)
**目标**: 实现 AI 能力

### 9.1 ONNX Runtime

#### Task 4.1: 集成 ONNX

**文件**: `src-tauri/Cargo.toml`

```toml
[dependencies]
ort = "1.0"
```

---

#### Task 4.2: NLP Engine

**文件**: `src-tauri/src/ai/nlp_engine.rs`

```rust
use ort::Environment;
use anyhow::Result;

pub struct NLPEngine {
    session: Option<ort::Session>,
}

impl NLPEngine {
    pub fn new() -> Self {
        Self { session: None }
    }

    pub async fn initialize(&mut self, model_path: &str) -> Result<()> {
        let environment = Environment::builder().build()?;
        self.session = Some(environment.new_session(model_path)?);
        Ok(())
    }

    pub async fn extract_transaction(&self, text: &str) -> Result<Transaction> {
        // 使用 ONNX 模型进行文本提取
        // 示例实现（正则表达式）
        let re = regex::Regex::new(r"(.+?)\s+(\d+\.?\d*)\s*元")?;
        if let Some(caps) = re.captures(text) {
            return Ok(Transaction {
                title: caps[1].to_string(),
                amount: caps[2].parse()?,
                // ... 其他字段
            });
        }

        Err(anyhow::anyhow!("无法解析"))
    }
}
```

---

### 9.2 交付物

| 交付物 | 说明 |
|--------|------|
| NLP Engine | 智能记账 |
| OCR Engine | 发票识别 |
| Tauri Commands | AI API |

---

## 10. Phase 5: 测试与部署

**时间**: Week 8 (5-7天)
**目标**: 测试和部署

### 10.1 测试

#### Task 5.1: Rust 单元测试

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_transaction() {
        // 测试逻辑
    }
}
```

---

### 10.2 构建

#### Task 5.2: 构建应用

```bash
# 开发
npm run tauri dev

# 构建
npm run tauri build

# 输出:
# - src-tauri/target/release/bundle/
#   - dmg (macOS)
#   - exe (Windows)
#   - deb/AppImage (Linux)
```

---

### 10.3 交付物

| 交付物 | 说明 |
|--------|------|
| 单元测试 | Rust + React 测试 |
| 集成测试 | 端到端测试 |
| 构建产物 | 各平台安装包 |

---

## 11. 里程碑与时间线

### 11.1 时间线总览

```
Week 1    Week 2-3   Week 4-5    Week 6-7    Week 8
│         │          │           │           │
▼         ▼          ▼           ▼           ▼
┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐
│Phase 1│ │Phase 2│ │Phase 3│ │Phase 4│ │Phase 5│
│项目   │ │Rust  │ │React │ │AI    │ │测试  │
│初始化 │ │后端  │ │前端  │ │能力  │ │部署  │
└──────┘ └──────┘ └──────┘ └──────┘ └──────┘
  │        │        │        │        │
  ▼        ▼        ▼        ▼        ▼
✅Tauri  ✅SQLite ✅UI组件 ✅ONNX  ✅测试
✅目录   ✅S3/R2  ✅页面  ✅NLP   ✅构建
✅配置            ✅状态  ✅OCR
```

### 11.2 关键里程碑

| 里程碑 | 时间 | 交付物 | 状态 |
|--------|------|--------|------|
| M1: 项目初始化完成 | Week 1 | Tauri 项目脚手架 | ⏳ 待开始 |
| M2: 后端核心完成 | Week 3 | Rust 后端 API | ⏳ 待开始 |
| M3: 前端界面完成 | Week 5 | React 前端界面 | ⏳ 待开始 |
| M4: AI能力完成 | Week 7 | AI 功能集成 | ⏳ 待开始 |
| M5: 测试部署完成 | Week 8 | 可发布的应用 | ⏳ 待开始 |

---

## 📚 附录

### A. Tauri 优势总结

| 优势 | 说明 |
|------|------|
| **轻量级** | 打包体积 <10MB |
| **Web技术** | 前端使用熟悉的技术 |
| **Rust后端** | 高性能、内存安全 |
| **跨平台** | 支持 Windows/macOS/Linux/Mobile |
| **学习成本低** | Web + Rust 基础 |

### B. 参考文档

- [Tauri 官方文档](https://tauri.app/)
- [Rust 官方文档](https://www.rust-lang.org/)
- [React 官方文档](https://react.dev/)
- [shadcn/ui 文档](https://ui.shadcn.com/)

### C. 工具链

- **IDE**: VS Code + rust-analyzer
- **版本控制**: Git
- **包管理**: npm + cargo

---

> **最后更新**: 2026-04-02
> **文档版本**: v1.0 (Tauri)
> **待评审**: ⏳ 等待确认后执行 Phase 1
