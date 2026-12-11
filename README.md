# zero2prod

跟随《Zero To Production In Rust》实现的 Rust 后端项目。

当前进度：第 1 章（项目初始化 + CI）。

## 开发前准备

- Rust stable 工具链，并安装 `rustfmt`、`clippy` 组件：

  ```bash
  rustup component add rustfmt clippy
  cargo install cargo-audit        # 依赖漏洞扫描
  cargo install cargo-tarpaulin    # 覆盖率（可选）
  ```

## 推送前请先本地通过 CI

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

本地过了再推送，避免「本地 OK、CI 挂」。

完整指南见 [docs/CI_GUIDE.md](docs/CI_GUIDE.md)，包括：每项检查的含义、常见失败原因、`cargo audit` / 覆盖率结果怎么读、PR 检查清单。
