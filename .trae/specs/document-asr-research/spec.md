# 实时语音识别（ASR）调研文档 Spec

## Why

项目计划集成移动端实时语音识别记账，需要先沉淀一份可执行的模型与架构调研文档，明确本地轻量 ONNX 兜底与云端优先策略，降低后续实现与选型成本。

## What Changes

- 在 `docs/` 下新增一份移动端优先的实时 ASR 调研文档，覆盖模型候选、体积/延迟约束与“云优先、本地兜底”运行策略。
- 更新 `docs/README.md`，将 ASR 调研文档纳入索引。
- 更新 `AGENTS.md`，将 ASR 调研文档纳入文档入口清单。

## Impact

- Affected specs: 文档体系、移动端 AI/语音能力选型、后续 ASR 集成方案设计
- Affected code: `docs/*`、`AGENTS.md`

## ADDED Requirements

### Requirement: ASR 调研文档

系统 SHALL 提供一份实时语音识别（ASR）调研文档，明确移动端优先的落地路线与关键约束。

#### Scenario: 文档内容覆盖

- **WHEN** 开发者阅读该文档
- **THEN** 文档应至少包含：
  - 目标与约束：移动端、普通话、本地模型 ≤50MB、可接受延迟约 300ms
  - 推荐路线：本地 VAD + 云端优先 ASR + 本地兜底 ASR
  - 模型建议：sherpa-onnx 流式 Zipformer-CTC（中文 small/int8 优先）、Silero VAD（onnx）
  - 不推荐说明：在本约束下对大模型（例如 Streaming Paraformer）的体积风险提示
  - 运行策略：`cloud_preferred` / `local_only` 的行为定义与降级条件
  - 体积控制方法：下载后核对 onnx 文件总大小，超标时的处理建议

### Requirement: 文档可发现性

系统 SHALL 在 `docs/README.md` 中提供该 ASR 调研文档的入口链接，并在 `AGENTS.md` 的 Documentation 段落中列出该文档。

#### Scenario: 查找入口

- **WHEN** 开发者从 `docs/README.md` 或 `AGENTS.md` 进入文档体系
- **THEN** 能在 1 次点击内定位到 ASR 调研文档。

