use lynx_host::{WindowConfig, run_window};
use lynx_wasm::WasmApp;

const DEFAULT_WASM: &str = "target/wasm32-unknown-unknown/release/lynx_rust_demo.wasm";

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_WASM.into());
    let wasm = std::fs::read(&path).unwrap_or_else(|e| {
        panic!("failed to read {path}: {e}\nrun: cargo build --lib --target wasm32-unknown-unknown --release")
    });
    run_window(WindowConfig::default(), WasmApp::new(wasm));
}
