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

## 应用配置

在仓库根目录运行 `cargo run --bin zero2prod`，服务默认监听 `127.0.0.1:8000`。
`APP_CONFIG_FILE` 可指定另一份 YAML 配置文件。从其他目录启动时，可以传入配置文件的绝对路径。

`APP__` 环境变量覆盖 YAML 中的对应值，嵌套字段用双下划线分隔。例如：

```bash
APP__APPLICATION_PORT=8080 cargo run --bin zero2prod
```

`database` 段的本地开发默认值与 `scripts/init_db.sh` 一致，可用
`APP__DATABASE__PASSWORD` 等变量覆盖。当前应用启动时读取这些字段，订阅接口尚未连接数据库。
