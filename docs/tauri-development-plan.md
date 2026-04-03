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

### 9.1 开发时间线

#### Week 6: Day 1-2 - NLP 模型集成
- [ ] 下载并转换 MiniLM-L6 分类模型 (25MB)
- [ ] 实现 NLP Engine 基础框架
- [ ] 实现交易分类功能
- [ ] 编写单元测试

**交付**: 基础智能记账功能 (交易分类)

#### Week 6: Day 3-4 - OCR 模型集成
- [ ] 下载并转换 PaddleOCR 模型 (20MB)
- [ ] 实现 OCR Engine 基础框架
- [ ] 实现文字检测和识别
- [ ] 实现票据结构化提取

**交付**: 小票扫描功能 (OCR 识别)

#### Week 6: Day 5 - 混合策略实现
- [ ] 实现本地/云端切换逻辑
- [ ] 实现模型加载和缓存
- [ ] 实现降级策略

**交付**: 混合 AI 引擎

#### Week 7: Day 1-3 - 高级 AI 功能
- [ ] 实现 NER 信息提取模型 (可选)
- [ ] 实现意图识别模型 (可选)
- [ ] 实现智能商家识别
- [ ] 实现智能金额提取

**交付**: 完整 AI 功能套件

#### Week 7: Day 4-5 - 用户界面集成
- [ ] 拍照/选图界面
- [ ] AI 进度提示
- [ ] 识别结果确认界面
- [ ] 模型管理界面 (下载/更新)

**交付**: AI 功能用户界面

---

### 9.2 本地 AI 模型选型

#### 9.2.1 NLP 模型推荐 (智能记账)

| 模型 | 大小 | 速度 | 准确率 | 中文支持 | 推荐场景 |
|------|------|------|--------|----------|----------|
| **MiniLM-L6-H384** | 25MB | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ✅ | **交易分类 (首选)** |
| **DistilBERT-base** | 80MB | ⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ✅ | 高精度分类 |
| **BERT-tiny-chinese** | 60MB | ⭐⭐⭐⭐ | ⭐⭐⭐ | ✅ | 信息提取 (NER) |
| **albert-base-chinese** | 45MB | ⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ✅ | 意图识别 |

**推荐组合方案**:
- **主模型**: MiniLM-L6-H384 (25MB) - 交易分类，速度快
- **辅助模型**: BERT-tiny-chinese (60MB) - 信息提取
- **可选模型**: albert-base-chinese (45MB) - 高级功能

**部署策略**:
1. **首次启动**: 下载 MiniLM-L6 (25MB) 用于基础分类
2. **高级功能**: 用户可选择性下载其他模型
3. **总大小**: 基础版 ~25MB，完整版 ~130MB
4. **降级方案**: 本地模型失败时，调用云端 API

**模型下载与转换**:
```bash
# 模型导出脚本
pip install onnxruntime transformers optimum

# 导出 MiniLM 分类模型
python - <<'EOF'
from transformers import AutoModelForSequenceClassification
from optimum.onnxruntime import ORTModelForSequenceClassification

model = ORTModelForSequenceClassification.from_pretrained(
    "microsoft/MiniLM-L6-H384-uncased",
    export=True
)
model.save_pretrained("src-tauri/models/onnx/minilm-classifier")
EOF

# 量化模型 (减小体积)
onnxruntime.quantization.quantize_dynamic(
    "models/onnx/minilm-classifier.onnx",
    "models/onnx/minilm-classifier-quant.onnx",
    weight_type=QuantType.QUInt8
)
```

#### 9.2.2 OCR 模型推荐 (票据扫描)

| 模型 | 大小 | 速度 | 准确率 | 中文支持 | 推荐场景 |
|------|------|------|--------|----------|----------|
| **PaddleOCR Lite** | 20MB | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ✅ | **首选 (综合最佳)** |
| **DB-Net + CRNN** | 23MB | ⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ✅ | 可定制性强 |
| **CRAFT + SVTR** | 37MB | ⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ✅ | 高精度需求 |
| **MMOCR Mobile** | 18MB | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ✅ | 移动端优化 |

**推荐组合方案**:
- **首选**: PaddleOCR Lite (20MB) - 检测+识别一体化
- **备选**: DB-Net (8MB) + CRNN (12MB) - 可定制性强
- **高精度**: CRAFT + SVTR (37MB) - 复杂票据使用

**性能预期**:
- **文字检测**: <200ms
- **文字识别**: <50ms/行
- **总耗时**: <500ms/张小票

**模型下载与转换**:
```bash
# PaddleOCR ONNX 模型获取
wget https://paddleocr.bj.bcebos.com/PP-OCRv3/chinese/ch_PP-OCRv3_det_slim_infer.tar
wget https://paddleocr.bj.bcebos.com/PP-OCRv3/chinese/ch_PP-OCRv3_rec_slim_infer.tar

# 转换为 ONNX
pip install paddle2onnx

python scripts/convert_paddleocr_to_onnx.py
```

```python
# scripts/convert_paddleocr_to_onnx.py
from paddle2onnx.command import convert

# 转换检测模型
convert(
    model_dir="ch_PP-OCRv3_det_slim_infer",
    save_file="src-tauri/models/onnx/ppocr_v3_det.onnx",
    opset_version=11,
)

# 转换识别模型
convert(
    model_dir="ch_PP-OCRv3_rec_slim_infer",
    save_file="src-tauri/models/onnx/ppocr_v3_rec.onnx",
    opset_version=11,
)
```

#### 9.2.3 模型文件结构

```
src-tauri/models/onnx/
├── nlp/
│   ├── minilm-classifier.onnx           # 25MB - 交易分类
│   ├── bert-tiny-ner.onnx               # 60MB - 信息提取
│   └── albert-intent.onnx               # 45MB - 意图识别
├── ocr/
│   ├── ppocr_v3_det.onnx                # 8MB  - 文字检测
│   ├── ppocr_v3_rec.onnx                # 12MB - 文字识别
│   └── ppocr_v3_quant.onnx              # 20MB - 量化版本
└── README.md
```

#### 9.2.4 Rust 集成实现

**文件**: `src-tauri/src/ai/mod.rs`

```rust
use ort::{Environment, Session};
use anyhow::Result;

pub struct AIModelManager {
    // NLP 模型
    pub classification_model: Option<Session>,  // MiniLM-L6
    pub ner_model: Option<Session>,             // BERT-tiny
    pub intent_model: Option<Session>,          // albert-base

    // OCR 模型
    pub ocr_detector: Option<Session>,          // DB-Net
    pub ocr_recognizer: Option<Session>,        // CRNN
}

impl AIModelManager {
    pub async fn new() -> Result<Self> {
        let env = Environment::builder()
            .with_name("XiaoShiZiAI")
            .build()?;

        // 基础模型: MiniLM 分类器 (首次启动必需)
        let classification_model = Some(
            Session::builder(&env)?
                .with_model_from_file("models/onnx/nlp/minilm-classifier.onnx")?
        );

        // 可选模型: 按需加载
        let ner_model = Self::load_optional_model(&env, "models/onnx/nlp/bert-tiny-ner.onnx").await?;
        let intent_model = Self::load_optional_model(&env, "models/onnx/nlp/albert-intent.onnx").await?;

        // OCR 模型
        let ocr_detector = Some(
            Session::builder(&env)?
                .with_model_from_file("models/onnx/ocr/ppocr_v3_det.onnx")?
        );
        let ocr_recognizer = Some(
            Session::builder(&env)?
                .with_model_from_file("models/onnx/ocr/ppocr_v3_rec.onnx")?
        );

        Ok(Self {
            classification_model,
            ner_model,
            intent_model,
            ocr_detector,
            ocr_recognizer,
        })
    }

    async fn load_optional_model(env: &Environment, path: &str) -> Result<Option<Session>> {
        match std::path::Path::new(path).exists() {
            true => Ok(Some(Session::builder(env)?.with_model_from_file(path)?)),
            false => Ok(None),
        }
    }
}
```

#### 9.2.5 混合策略实现

**文件**: `src-tauri/src/ai/hybrid_strategy.rs`

```rust
use reqwest::Client;
use anyhow::Result;

pub enum AIInferenceEngine {
    Local(AIModelManager),
    Cloud(Client),
}

impl AIInferenceEngine {
    pub async fn classify_transaction(&self, text: &str) -> Result<String> {
        match self {
            // 优先: 本地 ONNX 模型
            AIInferenceEngine::Local(manager) => {
                if let Some(model) = &manager.classification_model {
                    match self.local_classify(model, text).await {
                        Ok(result) => return Ok(result),
                        Err(e) => {
                            tracing::warn!("Local inference failed: {}, falling back to cloud", e);
                            // 降级到云端 API
                        }
                    }
                }
            }
            // 降级: 云端 API
            AIInferenceEngine::Cloud(client) => {
                return self.cloud_classify(client, text).await;
            }
        }

        Err(anyhow::anyhow!("All inference methods failed"))
    }

    async fn local_classify(&self, model: &Session, text: &str) -> Result<String> {
        // ONNX 推理实现
        // ... 使用 ort 库进行推理
        Ok("餐饮".to_string())
    }

    async fn cloud_classify(&self, client: &Client, text: &str) -> Result<String> {
        // 云端 API 调用
        let resp = client
            .post("https://api.xiaoshizhi.ai/classify")
            .json(&serde_json::json!({ "text": text }))
            .send()
            .await?;

        Ok(resp.json().await?)
    }
}
```

---

### 9.3 ONNX Runtime - 本地与云端模型支持

**文件**: `src-tauri/Cargo.toml`

```toml
[dependencies]
ort = "1.0"
reqwest = { version = "0.11", features = ["json"] }
```

**ONNX 模型支持策略**:

| 模型类型 | 支持方式 | 适用场景 | 优势 |
|---------|---------|---------|------|
| **本地 ONNX** | ort (ONNX Runtime) | 离线推理、隐私敏感 | 响应快、无网络依赖、隐私安全 |
| **云端 API** | reqwest (HTTP) | 复杂模型、大算力需求 | 准确率高、模型更新快 |

**混合策略**:
```
┌─────────────────────────────────────────────────────────────┐
│                    AI 模型选择策略                          │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  智能记账 (NLP)                                             │
│  ├─ 优先: 本地 ONNX 模型 (轻量级 NLP 模型)                  │
│  ├─ 降级: 云端 API (本地失败时)                             │
│  └─ 原因: 隐私敏感、响应快                                  │
│                                                             │
│  OCR 识别                                                   │
│  ├─ 优先: 本地 ONNX 模型 (轻量级 OCR 模型)                 │
│  ├─ 降级: 云端 API (复杂场景)                              │
│  └─ 原因: 隐私敏感、离线可用                               │
│                                                             │
│  智能分类                                                 │
│  ├─ 优先: 规则引擎 (本地)                                  │
│  ├─ 降级: 云端 ML API                                       │
│  └─ 原因: 简单场景无需 AI                                   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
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

### 9.4 交付物

| 交付物 | 说明 | 模型大小 |
|--------|------|---------|
| **NLP Engine** | 智能记账 (交易分类) | 25MB (基础) |
| **OCR Engine** | 小票扫描 (文字识别) | 20MB |
| **混合策略** | 本地 ONNX + 云端 API 降级 | - |
| **AI Commands** | Tauri API 接口 | - |
| **可选模型** | NER 信息提取 + 意图识别 | +105MB |
| **模型管理** | 下载、更新、缓存系统 | - |

**总大小**: 基础版 45MB，完整版 150MB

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
