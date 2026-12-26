# lynx-rust-demo

同一个 [Lynx](https://github.com/sany-creator/lynx-rust) 计数器，四种 Rust 用法（Dioxus、Leptos、Raw API、动态 Wasm）。点击蓝色文字，计数加一。

```sh
cargo run --bin dioxus  # Dioxus 声明式：更新 Signal
cargo run --bin leptos  # Leptos 细粒度响应式：直接更新文本节点
cargo run --bin raw     # 直接调用 Host + Renderer：更新文本节点

# 同一份 Dioxus 页面编译为 Wasm，由宿主内置纯 Rust wasmi 动态加载
cargo build --lib --target wasm32-unknown-unknown --release
cargo run --bin wasm
```

源码：[dioxus.rs](src/bin/dioxus.rs) · [leptos.rs](src/bin/leptos.rs) · [raw.rs](src/bin/raw.rs) · [lib.rs（Wasm Guest）](src/lib.rs) · [wasm.rs（Wasm Host）](src/bin/wasm.rs)
