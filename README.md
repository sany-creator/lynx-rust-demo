# lynx-rust-demo

同一个 [Lynx](https://github.com/sany-creator/lynx-rust) 计数器，两种 Rust 写法。点击蓝色文字，计数加一。

```sh
cargo run --bin dioxus  # 声明式：更新 Signal
cargo run --bin raw     # 直接调用 Host + Renderer：更新文本节点
```

源码：[dioxus.rs](src/bin/dioxus.rs) · [raw.rs](src/bin/raw.rs)
