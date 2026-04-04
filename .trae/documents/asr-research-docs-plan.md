# ASR 调研文档整理计划

## Summary

将“移动端实时语音识别（云端优先、本地兜底、≤50MB、约 300ms 延迟）”的调研结论固化为仓库文档，并把该文档接入现有文档索引与协作指南，同时补齐对应 spec 目录下的任务与验收勾选状态。

## Current State Analysis

- 已存在调研文档：[docs/asr-research.md](file:///Users/kbsonlong/Code/xiaoshizi/docs/asr-research.md)
  - 覆盖：移动端/普通话、≤50MB、~300ms、云优先本地兜底策略、推荐模型（sherpa-onnx streaming Zipformer-CTC small/int8 + Silero VAD）、Paraformer 体积超标说明、ORT Mobile 指南链接等。
- 文档索引已包含入口：[docs/README.md](file:///Users/kbsonlong/Code/xiaoshizi/docs/README.md)
- 协作指南已包含入口：[AGENTS.md](file:///Users/kbsonlong/Code/xiaoshizi/AGENTS.md)
- 已存在对应 spec 目录：[.trae/specs/document-asr-research/](file:///Users/kbsonlong/Code/xiaoshizi/.trae/specs/document-asr-research/)
  - `spec.md`、`tasks.md`、`checklist.md` 已建立，但任务与检查项尚未标记完成。

## Proposed Changes

### 1) 内容与链接核对（不改变范围，只补齐缺口）

- 核对 [docs/asr-research.md](file:///Users/kbsonlong/Code/xiaoshizi/docs/asr-research.md) 是否满足 spec 的“文档内容覆盖”要求：
  - 目标与约束（移动端、普通话、≤50MB、~300ms）
  - 组件拆分（VAD、本地兜底、云优先）
  - 模型建议（Zipformer-CTC small/int8、Silero VAD）
  - 不推荐说明（Paraformer 体积风险）
  - 运行策略（cloud_preferred / local_only、降级条件、并行准备）
  - 体积控制方法（下载后核对、超标处理）
  - 外部链接可追溯（模型列表/尺寸示例/ORT Mobile）
- 若发现缺口，仅做最小补齐（不引入云厂商细节、不新增实现内容）。

### 2) 入口一致性核对

- 核对 [docs/README.md](file:///Users/kbsonlong/Code/xiaoshizi/docs/README.md) 是否包含 `asr-research.md` 链接，且路径正确。
- 核对 [AGENTS.md](file:///Users/kbsonlong/Code/xiaoshizi/AGENTS.md) 的 Documentation 列表是否包含 `docs/asr-research.md`。

### 3) 规范化 spec 产物状态

在确认文档与入口均满足要求后：

- 更新 [.trae/specs/document-asr-research/tasks.md](file:///Users/kbsonlong/Code/xiaoshizi/.trae/specs/document-asr-research/tasks.md)：
  - 将 Task 1/2/3 以及子项全部勾选为完成。
- 更新 [.trae/specs/document-asr-research/checklist.md](file:///Users/kbsonlong/Code/xiaoshizi/.trae/specs/document-asr-research/checklist.md)：
  - 将全部检查项勾选为完成。

## Assumptions & Decisions

- 不在本次文档中绑定任何具体云厂商实现；仅抽象“云端 streaming ASR 接口 + 本地兜底 ASR 接口”的运行策略与降级条件。
- 本地兜底优先追求体积与延迟目标，因此优先推荐 sherpa-onnx 的中文 streaming Zipformer-CTC small/int8，并配合 Silero VAD。
- 文档以“后续实现的输入材料”为目的，避免提前设计代码结构或 API 细节到实现层面。

## Verification

- 阅读并对照：
  - [docs/asr-research.md](file:///Users/kbsonlong/Code/xiaoshizi/docs/asr-research.md)
  - [docs/README.md](file:///Users/kbsonlong/Code/xiaoshizi/docs/README.md)
  - [AGENTS.md](file:///Users/kbsonlong/Code/xiaoshizi/AGENTS.md)
  - [.trae/specs/document-asr-research/spec.md](file:///Users/kbsonlong/Code/xiaoshizi/.trae/specs/document-asr-research/spec.md)
  - [.trae/specs/document-asr-research/checklist.md](file:///Users/kbsonlong/Code/xiaoshizi/.trae/specs/document-asr-research/checklist.md)
- 通过标准：
  - 文档满足 spec 的覆盖范围
  - 入口链接正确
  - tasks.md 与 checklist.md 全部勾选完成，反映“已交付”状态

