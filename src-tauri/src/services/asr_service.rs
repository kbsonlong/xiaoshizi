#[cfg(target_os = "android")]
#[path = "asr_service_android.rs"]
mod asr_service_android;
#[cfg(not(target_os = "android"))]
#[path = "asr_service_desktop.rs"]
mod asr_service_desktop;

#[cfg(target_os = "android")]
pub use asr_service_android::*;
#[cfg(not(target_os = "android"))]
pub use asr_service_desktop::*;
