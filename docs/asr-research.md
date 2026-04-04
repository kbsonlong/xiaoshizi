# 实时语音识别（ASR）调研与方案（移动端优先）

## 1. 目标与约束

- 主要终端：移动端（iOS/Android）
- 语言：普通话为主
- 本地模型体积：≤ 50MB（含 ASR + VAD）
- 体验目标：可接受端到端延迟约 300ms（以“开始出字/可用结果”为准）
- 运行策略：云端优先，本地模型兜底（离线/弱网/云异常自动降级）

## 2. 推荐路线（优先落地）

### 2.1 组件拆分

- VAD（本地）：负责端点检测、降噪意义上的“说话段”切分、节能与降传输量
- ASR（云端优先）：流式识别（partial/final）
- ASR（本地兜底）：流式识别（partial/final），在云不可用时保证可用性

### 2.2 模型与工具链建议

#### 本地兜底 ASR：sherpa-onnx Streaming Zipformer-CTC（中文 small + int8 优先）

- 选择理由：
  - 直接提供流式（Streaming）ASR 预训练 ONNX 模型（含中文、int8 版本、small 版本）
  - 工程化成熟：包含端点、解码、示例与多端集成经验
- 模型入口（在线 CTC 模型列表，包含中文 Zipformer-CTC streaming 与 small/int8 版本）：
  - https://k2-fsa.github.io/sherpa/onnx/pretrained_models/online-ctc/index.html

#### VAD：Silero VAD（ONNX）

- 选择理由：
  - 端点检测对 300ms 体验非常关键：减少无声推理、提升“判定一句话结束”的稳定性
  - 适合作为云端与本地共同的前置步骤（同一套 VAD 切段策略）
- 下载入口（预训练模型索引页包含 `silero_vad.onnx` 链接）：
  - https://k2-fsa.github.io/sherpa/onnx/pretrained_models/

#### 不推荐（在本约束下）

- Streaming Paraformer（即使 int8）：
  - 体积通常远超 50MB。官方文档示例中 int8 仍是 encoder 158MB、decoder 68MB 量级。
  - 适合追求更高准确率且允许更大模型的场景。
  - 参考： https://k2-fsa.github.io/sherpa/onnx/pretrained_models/online-paraformer/paraformer-models.html

## 3. 云端优先 + 本地兜底：运行时策略

### 3.1 配置项

- `asrMode`：
  - `cloud_preferred`：默认推荐
  - `local_only`：完全离线（仅本地）

### 3.2 降级条件（cloud_preferred）

从云端降级到本地的触发条件建议包含：

- 云连接建立失败（首次握手失败）
- 云端连接中断或服务端主动关闭
- 连续 N 秒无任何识别返回（超时）
- 客户端检测到离线/弱网不可用

降级原则：

- 降级后本句不强行切回云，避免文本抖动；等本句结束后再尝试恢复云端。

### 3.3 并行准备

为了降低首字延迟：

- 云端：提前建立 streaming 连接（带超时）
- 本地：初始化 VAD；本地 ASR 模型可按需懒加载（首次需要兜底时加载），或后台低优先级预加载

## 4. 300ms 延迟目标的关键点

延迟主要由“链路设计”决定，而不仅是模型本身：

- VAD 端点：减少无效推理与上行；更快稳定地收敛为 final
- 解码策略：CTC greedy search 更利于低延迟（代价是略降准确率）
- 分帧/分包：更小 chunk 更低延迟但更耗电；需要在移动端做折中
- 移动端推理执行提供者（Execution Provider）：
  - 建议先 CPU/XNNPACK 跑通，再按需要尝试 CoreML（iOS）提升性能
  - 参考 ONNX Runtime Mobile 指南： https://onnxruntime.ai/docs/tutorials/mobile/

## 5. 体积控制方法（≤50MB）

落地时不要靠猜，需要“下载后核对实际文件大小”：

- ASR 模型包解压后统计 `*.onnx` 总和（+ tokens 等文本资源）
- 再加上 `silero_vad.onnx`
- 若超过预算：
  - 优先换 small/int8 版本
  - 或将本地 ASR 降为“短语级兜底”（更小词表/更小模型）并提升云端覆盖

## 6. 后续落地建议（下一阶段任务拆分）

1. 选定 1 个中文 small-int8 streaming CTC 模型并下载，核对总大小是否满足预算
2. 在桌面端先跑通“VAD + 流式识别”最小链路（验证延迟与准确率预期）
3. 再进入移动端集成（音频采集、权限、后台、耗电）
4. 云端供应商未定前，先抽象统一接口：
   - `start() / stop() / pushAudioFrame() / onPartial / onFinal / onError`
   - 云端实现与本地实现对齐输出格式，便于切换

