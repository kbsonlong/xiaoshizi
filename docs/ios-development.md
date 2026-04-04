# iOS 开发与真机安装

## 1. 说明

本项目使用 Tauri v2 iOS 支持进行构建与运行。iOS 真机安装需要 Xcode 完整工具链与代码签名配置。

## 2. iOS 模拟器运行

### 2.1 确认 Xcode 工具链

模拟器/设备枚举依赖 `xcrun simctl`。如果出现无法找到 simctl，通常是 `xcode-select` 指向了 CommandLineTools 而不是完整 Xcode。

期望输出类似：

- `xcode-select -p` 指向 `/Applications/Xcode.app/Contents/Developer`
- `xcrun --find simctl` 可以找到路径

### 2.2 指定 Simulator 运行（避免交互输入）

```bash
npx tauri ios dev "iPhone 17"
```

如果需要更多日志：

```bash
npx tauri ios dev -v "iPhone 17"
```

## 3. iOS 真机安装（无付费开发者账号）

没有付费的 App Store 开发者账号也可以装到自己的 iPhone 上测试（Free Provisioning / Personal Team）。限制通常是证书有效期较短，需要定期重新签名。

### 3.1 前置条件

- iPhone 数据线连接 Mac，并在手机上点“信任此电脑”
- iPhone 开启开发者模式：设置 → 隐私与安全性 → 开发者模式（按提示重启开启）
- Xcode 已安装并打开过一次

### 3.2 在 Xcode 登录 Apple ID

Xcode → Settings/Preferences → Accounts → “+” → Apple ID 登录。

### 3.3 通过 Xcode 配置签名并安装

建议先打开工程并在 Xcode 中完成签名配置：

```bash
npx tauri ios dev --open
```

在 Xcode 里：

- 选择 `xiaoshizhi-bookkeeping_iOS` target
- Signing & Capabilities：
  - 勾选 Automatically manage signing
  - Team 选择你的 Apple ID（通常显示 Personal Team）
  - 如果提示 Bundle ID 冲突，将 Bundle Identifier 改为唯一值
- 顶部设备选择你的 iPhone，点击 Run 安装

### 3.4 手机上的信任

如果首次安装后无法打开：

设置 → 通用 → VPN 与设备管理（或“设备管理”）→ 信任对应开发者。

## 4. 常见错误

### 4.1 xcodebuild exit code 65：requires a development team

表现为：

- `Signing for "..._iOS" requires a development team`

处理方式：

- 按 3.2/3.3 完成 Xcode 登录与 Signing 设置

