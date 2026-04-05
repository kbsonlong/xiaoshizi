fn main() {
    tauri_build::build();

    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("android") {
        cc::Build::new()
            .cpp(true)
            .file("build/android/libcpp_verbose_abort_shim.cc")
            .compile("cpp_verbose_abort_shim");
    }
}
