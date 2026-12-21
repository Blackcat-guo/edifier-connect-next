fn main() {
    tauri_build::build();

    // Android 16（API 36）起，64 位设备可能使用 16 KB 内存页。
    // 原生库里的 LOAD 段若按 4 KB 对齐，页大小切到 16 KB 后会直接加载失败。
    // 官方要求：所有 LOAD 段的 p_align ≥ 0x4000（16384）。
    //
    // 依据：实测本项目 Android 产物
    //   gen/android/app/build/intermediates/merged_jni_libs/universalDebug/.../arm64-v8a/libedifier_connect_next_lib.so
    // 的 `llvm-readelf -lW` 输出里四个 LOAD 段的 Align 全是 0x1000（4 KB），
    // 即「未开 16 KB 支持」。NDK r27 的链接器默认仍是 4 KB，需要显式指定。
    //
    // -z max-page-size=16384 会把段对齐抬到 16 KB。
    // 只对 Android 目标加，桌面端不受影响。
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
    }
}
