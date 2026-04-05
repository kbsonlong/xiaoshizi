# Android 问题排查（Tauri v2）

## 1. 安装后点开秒闪退（启动阶段）

### 1.1 典型现象

- 点击 App 图标后立刻闪退
- Logcat 里出现 `UnsatisfiedLinkError` / `dlopen failed` / `cannot locate symbol`

### 1.2 快速抓日志

```bash
adb logcat -c
adb shell am start -n com.xiaoshizi.bookkeeping/.MainActivity -W
adb logcat -d -v time | grep -E "AndroidRuntime|FATAL EXCEPTION|UnsatisfiedLinkError|dlopen failed" | head -n 120
```

如果 `adb devices` 显示多个设备，给 adb 命令加 `-s <serial>`，例如：

```bash
adb devices
adb -s <serial> logcat -c
adb -s <serial> shell am start -n com.xiaoshizi.bookkeeping/.MainActivity -W
```

### 1.3 根因 A：缺少 `libonnxruntime.so`（由 sherpa 依赖链引起）

**Logcat 关键行示例：**

```
dlopen failed: library "libonnxruntime.so" not found: needed by .../libsherpa-onnx-c-api.so
```

**原因：**

- Rust 主库依赖 `sherpa-rs-sys`，其动态库 `libsherpa-onnx-c-api.so` 还依赖 `libonnxruntime.so`
- APK 未包含 `libonnxruntime.so` 时，启动阶段加载 native 库就会崩

**修复：**

- 在 Android Gradle buildSrc 的 Rust 构建任务结束后，把依赖的 `.so` 拷贝到 `gen/android/app/src/main/jniLibs/<abi>/`，确保打进 APK
- 相关实现：
  - [BuildTask.kt](file:///Users/kbsonlong/Code/xiaoshizi/src-tauri/gen/android/buildSrc/src/main/java/com/xiaoshizi/bookkeeping/kotlin/BuildTask.kt)
  - [RustPlugin.kt](file:///Users/kbsonlong/Code/xiaoshizi/src-tauri/gen/android/buildSrc/src/main/java/com/xiaoshizi/bookkeeping/kotlin/RustPlugin.kt)

### 1.4 根因 B：缺少 libc++ 内部符号 `__libcpp_verbose_abort`

**Logcat 关键行示例：**

```
dlopen failed: cannot locate symbol "_ZNSt6__ndk122__libcpp_verbose_abortEPKcz" referenced by .../libxiaoshizhi_bookkeeping_lib.so
```

**原因：**

- Rust 产物（或其依赖）在当前 Android/NDK 组合下引用了 `std::__ndk1::__libcpp_verbose_abort(...)`
- 设备运行时的 libc++ 环境找不到该符号，导致加载 Rust 主库失败

**修复：**

- 给 Android target 增加一个很小的 C++ shim，提供 `std::__ndk1::__libcpp_verbose_abort(...)` 并直接 `abort()`，避免 dlopen 阶段失败
- 相关实现：
  - [build.rs](file:///Users/kbsonlong/Code/xiaoshizi/src-tauri/build.rs)
  - [libcpp_verbose_abort_shim.cc](file:///Users/kbsonlong/Code/xiaoshizi/src-tauri/build/android/libcpp_verbose_abort_shim.cc)
  - [Cargo.toml](file:///Users/kbsonlong/Code/xiaoshizi/src-tauri/Cargo.toml)（build-dependencies 增加 `cc`）

### 1.5 验证 APK 是否包含关键 so

```bash
unzip -l src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk \
  | grep -E "lib/arm64-v8a/(libc\\+\\+_shared\\.so|libonnxruntime\\.so|libsherpa-onnx-c-api\\.so|libxiaoshizhi_bookkeeping_lib\\.so)"
```

## 2. 构建相关坑位

### 2.1 i686/x86 构建失败（ocr-rs 需要 cmake）

**现象：**

- 构建 i686/x86 时，`ocr-rs` 会提示没有预编译 MNN，转而尝试从源码构建
- 本机缺少 `cmake` 或环境不完整会导致构建失败

**建议：**

- 真机优先只构建 `aarch64`（arm64-v8a）
- 模拟器只在需要时构建 `x86_64`

```bash
npx tauri android build --apk --debug --target aarch64
```

## 3. 设备调试常用命令

- 列出设备：`adb devices`
- 清日志：`adb logcat -c`
- 启动 Activity：`adb shell am start -n com.xiaoshizi.bookkeeping/.MainActivity -W`
- 过滤崩溃：`adb logcat | grep -E "AndroidRuntime|FATAL EXCEPTION|UnsatisfiedLinkError|dlopen failed"`

