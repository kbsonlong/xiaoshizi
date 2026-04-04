# 常见问题排查

## 1. iOS 相关

### 1.1 `xcrun simctl` 找不到或 exit code 72

常见原因：`xcode-select -p` 指向了 `/Library/Developer/CommandLineTools`，没有完整 Xcode。

处理方式：

- 安装/打开完整 Xcode，并把 active developer directory 切到 Xcode

### 1.2 `xcodebuild` exit code 65：requires a development team

原因：未配置 iOS target 的签名 Team。

处理方式：按 [ios-development.md](ios-development.md) 完成 Xcode 的 Accounts 登录与 Signing & Capabilities 配置。

### 1.3 iOS 模拟器启动即闪退（WebKit/CFRelease SIGTRAP）

如果 crash 栈中出现 `wry::webview_version` / `platform_webview_version` 并在 `NSBundle bundleWithIdentifier("com.apple.WebKit")` 附近崩溃：

- 当前仓库已对 `tauri-runtime-wry` 做了 iOS 侧绕过：iOS 上不调用该检测，避免触发系统框架崩溃
- 对应实现位于 `src-tauri/vendor/tauri-runtime-wry-2.10.1/`
- `src-tauri/Cargo.toml` 通过 `[patch.crates-io]` 指向本地 vendor

## 2. 前端/构建

### 2.1 无前端测试

目前没有独立的前端测试 runner。建议以 `npm run build` 作为基础检查。

