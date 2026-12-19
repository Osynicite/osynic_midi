# AGENTS.md

本文件面向在该仓库中工作的编码 Agent 和自动维护工具。开始修改前先读完本文件；
面向人的贡献流程见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 项目概览

- `src/core.rs`：`Config` 校验与键名解析、八度换算、MIDI 消息解析、`ActiveKeys` 按键状态机、`KeyboardMapper`。
- `src/mapper.rs`：真实 MIDI 输入连接、事件队列、键盘输出与 Ctrl+C 收尾。
- `src/discovery.rs`：`configs/` 与 MIDI 输入端口枚举；`src/interactive.rs`、`src/create_config.rs` 是 `cli` feature 下的交互入口。
- `src/main.rs`：`osynic-midi` 二进制，负责参数解析、模式选择与子命令分发。
- `tests/`：离线回归测试；`configs/` 是随仓库发布的合成配置；`examples/` 是示例，不是第二套实现。
- `.github/workflows/ci.yml` 是质量门禁；`.github/workflows/release.yml` 负责三目标构建、默认 dry-run 上传与 tag Release。
- `README_EN.md` 通过 `#![doc = include_str!("../README_EN.md")]` 成为 crate 文档，其中 Rust 示例必须是可编译的 `rust,no_run` doctest。

## 必须遵守的不变量

1. **按键状态必须平衡。** 只有实际 Press 的音符才能进入活动状态；力度阈值、重复 Note On、同键多音符与退出释放都交给 `ActiveKeys`，不要在回调或示例里再实现一套状态。
2. **MIDI 解析保持通道无关。** 用状态高 4 位识别 Note On/Off，支持全部 16 个通道；velocity 0 的 Note On 视为 Note Off；错误长度、其他状态与越界数据返回 `None`。
3. **配置在读入和创建时校验。** 阈值与音符为 `0–127`，八度键为规范写法 `"-1"`–`"9"`（`note_to_pitch` 返回 `i8`），音高仅限 `PITCH_NAMES`，键名统一走 `key_from_label`；不要绕过 `Config::validate`。
4. **公开入口不得 panic 或吞错。** 不用下标/未检查运算处理 MIDI 或配置输入，不把锁中毒或键盘注入失败变成 `Ok(())`；库代码不为不可信输入新增 `unwrap`/`expect`。
5. **CLI 行为要可脚本判定。** 非法 `-m`、无法读取的配置必须非零退出而不是退回交互提示；`-c/-m` 不跳过设备选择，不要在文档中把它写成完全非交互。
6. **feature 声明要真实。** `cli` 控制 `clap`、`inquire`、二进制与交互模块；`examples/lib_usage.rs` 只依赖核心库并保持硬件无关。改动依赖或 feature 后同时验证默认与 `--no-default-features`。不要把 `--all-targets` 或 `--all-features` 从 CI 去掉来换取绿色。
7. **测试必须离线合成。** 不依赖真实 MIDI 设备、网络、当前时间或桌面按键注入；修改 bug 先写能复现的合成测试。测试夹具放 `tests/`/`CARGO_TARGET_TMPDIR`，不提交真实键盘输入或私人数据。
8. **不要提交生成物。** `target/`、临时报告、编辑器/系统文件不进入 Git；不要为了让 Clippy 通过加全局 `allow`。
9. **文档事实先于版式。** 以实际 API、`Cargo.toml` 与 workflow 为准；`README.md`/`README_EN.md` 同序镜像，纯 Markdown，不写无基准的性能或“全部平台已验证”声明。

## 常用命令

在仓库根目录执行，与 CI 一致：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked
cargo check --no-default-features --all-targets --locked
```

MSRV 为 Rust 1.85.0，额外用该工具链运行 `cargo +1.85.0 test --all-features --locked` 与无默认 feature 检查。
Ubuntu/Debian 需要 `libasound2-dev` 与 `pkg-config`；Windows 本地命令相同。Linux/macOS 的实体输入未在本机验证，不要补写成功结论。

## 测试策略

- `tests/midi_state.rs`：通道 1/16、错误长度、非 Note、越界数据、velocity 0、阈值过滤、重复 Note On、共享键与 `release_all`。
- `tests/config_validation.rs`：14 个内置配置、非法阈值/音符/八度/音名/键名、`note_to_pitch` 边界与合法键名全集。
- `tests/cli.rs` 与 `src/main.rs` 单元测试：帮助、配置列表、非法模式、顶层参数、缺失配置、模式来源优先级。
- 新增配置行为先构造最小 JSON；新增 MIDI 行为先构造 3 字节合成消息；断言纯决策结果，不调用 Enigo 或 midir。

## 工作方式

- 先看 `git status` 与现有 diff；只暂存本任务文件，不覆盖用户改动。
- 一个逻辑改动一个提交；提交信息使用 Conventional Commits 并引用对应 Issue；PR 写 `Fixes #N` 与验证证据。
- 提交前运行 `git diff --check` 与完整门禁；等待 PR/默认分支 CI 成功且 annotations 为 0 再合并。
- 不手改生成物；改 workflow 后用 actionlint 检查，发布相关改动用 `workflow_dispatch` 的 `dry_run=true` 验证。
- 不执行 `cargo publish`、创建正式 tag/Release 或发布 npm 包，除非维护者明确授权并指定版本；流程见 [RELEASING.md](RELEASING.md)。
- 更新 README 时同步 `README_EN.md`、相关文档与根 [CHANGELOG.md](CHANGELOG.md)；版本号与已发布状态必须以 crates.io 与 Git 历史为准。
