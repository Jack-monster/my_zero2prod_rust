# CI 检查指南

本项目的 CI 定义在 [`.github/workflows/ci.yml`](../.github/workflows/ci.yml)。
每次向 `main` 推送或提交 PR，都会运行以下检查：

| # | 检查项 | CI 中的命令 | 本地对应命令 |
|---|---|---|---|
| 1 | 代码格式化 | `cargo fmt --all -- --check` | 相同 |
| 2 | 静态检查 | `cargo clippy --all-targets --all-features -- -D warnings` | 相同 |
| 3 | 单元测试 | `cargo test --verbose` | 相同 |
| 4 | 依赖漏洞扫描 | `cargo audit` | 相同 |
| 5 | 测试覆盖率 | `cargo tarpaulin --ignore-tests` | 相同（可选） |

**目标：推代码之前，在本地把 1–4 全部跑通，覆盖率 Job 当作参考报告。**

---

## 一、提交前自查（必须做）

在项目根目录依次执行，**每一步都必须成功**才能推送：

```bash
# 1. 清理格式（自动改，不用手动调）
cargo fmt --all
cargo fmt --all -- --check          # 确认没有残留差异，无输出 = 通过

# 2. 静态检查：注意是 --all-targets，测试代码也会被检查
cargo clippy --all-targets --all-features -- -D warnings

# 3. 跑全部测试，包括文档测试
cargo test --verbose
```

三条都通过后，基础检查里的 6 项（fmt / clippy / test / audit 中前三项）就稳了。

> 建议把前两条合成一条方便输入，例如在 shell 里定义：
> `alias ci='cargo fmt --all && cargo clippy --all-targets --all-features -- -D warnings && cargo test'`
> 然后每次推送前执行 `ci`。

## 二、为什么本地过了、CI 还是挂

**这是最常见的情况**，原因基本只有以下几类，按出现频率排序：

### 1. 本地没跑 clippy，只跑了 `cargo test`

`cargo test` 通过 ≠ clippy 通过。CI 是 `-D warnings`，**任何一个 warning 都会变成失败**：

```
error: this `if` has identical blocks
  --> src/lib.rs:12:13
  = note: `-D clippy::if-same-then-else` implied by `-D warnings`
```

本地跑 clippy 看到 warning 时，正确做法是**改代码**。
只有在确认是误报、并且能说清理由时，才局部屏蔽：

```rust
#[allow(clippy::too_many_arguments)]  // 理由：这里的参数确实来自一个固定协议
fn handle(...) {}
```

不要在整个 crate 顶部写 `#![allow(warnings)]` 来糊弄 CI。

### 2. 只在本地跑了 `cargo build` 或 IDE 的检查

IDE 可能用不同版本的 rustc/clippy，或者没开 `--all-features` / `--all-targets`。
以命令行结果为准，原则是：**CI 怎么跑，本地就怎么跑**。

### 3. 依赖问题：`cargo audit` 失败

这个检查的是**第三方依赖的已知漏洞**（[RustSec 数据库](https://rustsec.org/)），和你的代码无关：

```
error: 1 vulnerability found!
ID: RUSTSEC-2024-xxxx
   Package: some-crate v0.3.1
   Title: ...
```

处理顺序：

1. 看漏洞是否影响你实际用到的功能（`cargo audit` 输出里会写）；
2. 能升级就升级对应的依赖；
3. 暂时没法升级，就写进 `deny.toml` / `.cargo/audit.toml` 忽略，并在 PR 里说明原因和跟踪计划。

### 4. 本地没有的依赖、CFLAGS、链接器

CI 跑在 `ubuntu-latest`，**和你本机 macOS 环境不同**。
常见的坑：依赖要求特定系统库（如 `libssl-dev`、`pkg-config`），本地 brew 装了就过、CI 上没有。
遇到就加到 workflow 的安装步骤里，而不是关闭检查。

### 5. 测试里有个用例是偶然失败的

网络请求、端口占用、时间相关的测试最容易偶发失败。
重新跑一次如果就过了，需要回头把这个测试改成稳定测试，**不要只点 Rerun**。

## 三、本地安装 cargo-audit 和 tarpaulin（首次）

本地只有 `cargo fmt`、`cargo clippy`，`cargo audit` 和 `cargo tarpaulin` 需要另装：

```bash
cargo install cargo-audit        # 依赖漏洞扫描
cargo install cargo-tarpaulin    # 覆盖率统计
```

> macOS 上 tarpaulin 支持有限，覆盖率报告在本地跑不出来是正常的，
> 以 GitHub Actions 上的结果为准。`cargo-audit` 在 macOS 上完全可用。

安装完成后：

```bash
cargo audit                      # 只看依赖漏洞，几秒钟
```

## 四、覆盖率 Job 怎么看

```bash
cargo tarpaulin --ignore-tests
```

- 输出的百分比表示**业务代码被测试执行到的比例**；
- `--ignore-tests` 表示测试代码本身不计入分母；
- **当前配置没有设置阈值**，所以数字多低都不会让 CI 失败，只会在日志里给出报告；
- 它真正会失败的只有：有测试失败、测试 panic 或超时、工具链/环境不兼容。

覆盖率的作用是**发现问题、不是卡人**：如果新增了一大块业务代码却发现覆盖率没怎么变，说明这些代码没有被测到，应该补测试。

## 五、Linux 环境验证（可选）

如果怀疑「本地过、CI 不过」是系统差异导致的，可以显式跑一遍 Linux：

```bash
docker run --rm -v "$PWD":/app -w /app rust:stable \
  sh -c "cargo fmt --all -- --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test"
```

（注意：镜像里同样需要 rustfmt/clippy 组件和 tarpaulin，这一步只是近似 CI 环境。）

## 六、PR 提交前检查清单

推送前逐条确认：

- [ ] `cargo fmt --all -- --check` 无输出
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` 无错误
- [ ] `cargo test` 全部通过
- [ ] 新增的依赖跑过 `cargo audit`，没有新引入的漏洞
- [ ] 新增的功能**确实有对应的测试**（覆盖率没变化就是信号）
- [ ] 没有用 `#[allow(...)]` 或 `#[ignore]` 敷衍问题（如果有，PR 里说明原因）
- [ ] 本地分支从最新 `main` 上更新过，避免合入旧代码

## 七、CI 挂了怎么排查

1. 打开仓库 **Actions** 页 → 点进失败的运行 → 找到红色 ❌ 的 Job；
2. 展开失败的 step，看报错信息；
3. 对照上文的「本地自查」命令，在本地**原样复现**；
4. 修好之后，本地再跑一遍完整流程；
5. 推送修复。

> 判断标准：本地完整跑完 `fmt` / `clippy`（`-D warnings`）/ `test` 三条都通过，
> 再推送，基本就不会再出现「本地过、CI 挂」。
