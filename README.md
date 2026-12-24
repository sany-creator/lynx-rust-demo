# lynx-rust-demo

同一个 [Lynx](https://github.com/sany-creator/lynx-rust) 计数器，三种 Rust 用法（静态声明式、Raw API、动态 Wasm）。点击蓝色文字，计数加一。

```sh
cargo run --bin dioxus  # 声明式：更新 Signal
cargo run --bin raw     # 直接调用 Host + Renderer：更新文本节点

# 同一份 Dioxus 页面编译为 Wasm，由宿主内置 WAMR 动态加载
cargo build --lib --target wasm32-unknown-unknown --release
cargo run --bin wasm
```

源码：[dioxus.rs](src/bin/dioxus.rs) · [raw.rs](src/bin/raw.rs) · [lib.rs（Wasm Guest）](src/lib.rs) · [wasm.rs（Wasm Host）](src/bin/wasm.rs)
