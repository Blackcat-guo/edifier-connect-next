//! Android BLE 桥：把 Kotlin 侧的 `BluetoothGatt` 包成对 Rust 可见的插件命令。
//!
//! 为什么必须是插件而不是直接写 Rust：Android 的 GATT 是 Java 对象，Rust 侧只能通过
//! JNI/插件通道拿；Tauri 2 的移动插件就是这么接的（`run_mobile_plugin` 走 IPC 到 Kotlin）。
//!
//! Kotlin 实现在 `android/src/main/java/com/edifier/ble/BleBridge.kt`。

use std::sync::OnceLock;

use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::Wry;

/// 全局插件句柄。
///
/// 传输层（`src/ble_android.rs`）的 `Engine::new()` 没有 `AppHandle` 参数，而移动端拿
/// GATT 必须走插件通道——所以句柄在插件 setup 时存进全局，之后所有命令共用。
/// 只在 Android 上注册，桌面端 `bridge()` 返回 `None`。
static BRIDGE: OnceLock<PluginHandle<Wry>> = OnceLock::new();

/// 取插件句柄；未注册时返回 `None`（调用方应如实报「尚未接入」而不是 panics）。
pub fn bridge() -> Option<&'static PluginHandle<Wry>> {
    BRIDGE.get()
}

/// 注册插件。只能在 Android 下调用；桌面端不要挂。
///
/// 固定 `Wry` 运行时：手机端只有 Wry 一种实现，且句柄要存进全局 `OnceLock`，
/// 泛型 `R` 没法放进静态变量。
pub fn init() -> TauriPlugin<Wry> {
    Builder::<Wry>::new("blebridge")
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.edifier.ble", "BleBridge")?;
            // 一个进程只注册一次；重复注册是编程错误，这里只忽略。
            let _ = BRIDGE.set(handle);
            let _ = app;
            Ok(())
        })
        .build()
}
