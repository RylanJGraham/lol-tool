/// DXGI/D2D overlay is DISABLED — Tauri transparent window handles overlay rendering.
/// The `windows` crate is kept for minimal Win32 APIs if needed in future,
/// but all visual output goes through the Tauri canvas frontend.
///
/// This stub exists so that `main.rs` can call `DxgiOverlay::create()`
/// without compilation errors. It always returns "not needed" so the
/// app falls back to the Tauri window seamlessly.

pub struct DxgiOverlay;

impl DxgiOverlay {
    pub fn create() -> Result<Self, String> {
        tracing::info!("DXGI overlay skipped — using Tauri transparent window");
        Err("Tauri transparent window is the overlay".to_string())
    }
}
