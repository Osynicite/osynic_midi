# Changelog

## [Unreleased]

### Added

- 新增 GitHub Actions CI：Linux 上的 fmt、全目标全特性 Clippy `-D warnings`、全特性测试、doc tests、无默认 feature 检查，MSRV 1.85.0 测试，以及 Windows 上的 Clippy/测试。
- 发布 workflow 支持 `workflow_dispatch` 的 `dry_run`（默认 true）：只构建并上传 Linux x86_64、Windows x86_64、macOS x86_64 的 `osynic-midi` 归档，不创建 Release；tag 推送才执行 Release job。
- CI 与发布 workflow 使用 `actions/checkout@v7`、`actions/upload-artifact@v7`、`actions/download-artifact@v8`，移除 Node.js 20 弃用注解；macOS x86_64 发布构建固定使用 `macos-15-intel` runner。
- 新增中文 `AGENTS.md`、`CONTRIBUTING.md`、`RELEASING.md`、根 `CHANGELOG.md`、中文 Issue 表单与 PR 模板。
- 新增 [配置格式](docs/configuration.md) 说明，并把 README_EN 接入 crate 文档与 `rust,no_run` doctest。

### Changed

- `Config::load` 现在会校验力度阈值、音符范围、八度/音名与按键标签；此前可加载但运行时静默无效的配置会直接返回带字段信息的错误。
- `Config::note_to_pitch` 的八度返回值改为标准 MIDI 八度 `i8`（`-1..=9`），八度模式配置与交互式创建接受 `"-1"` 到 `"9"`。
- CLI 的 `-m/--mode` 只接受 `notes` 或 `octaves`（不区分大小写）；非法值和配置文件读取失败会立即报错并以非零状态退出，不再退回模式选择提示。
- 顶层 `-c/--config` 与 `-m/--mode` 不带子命令时也会启动已有配置流程；`-c/-m` 只跳过配置/模式提示，MIDI 设备选择仍为交互式。
- `clap` 与 `inquire` 改为 `cli` feature 的可选依赖，二进制和旧 CLI 示例声明 `required-features = ["cli"]`；`--no-default-features` 可用于仅构建库。
- 按 Osynic 文档规范重写中英文 README 为同序镜像，移除装饰性 HTML/emoji/TOC、无依据的性能/稳定性/维护状态声明，并纠正“`-c/-m` 完全非交互”、不受支持的键名与跨项目污染内容。
- `examples/lib_usage.rs` 收敛为无需 MIDI 设备的核心库示例，只演示配置读取、映射查询与 `ActiveKeys` 决策，不再初始化键盘输出。

### Fixed

- MIDI Note On/Off 现在按状态高 4 位识别并支持全部 16 个通道；非 Note、错误长度和越界数据会被忽略。
- 映射器现在跟踪实际按下的音符与共享按键：低于力度阈值的音符不会在 Note Off 时误释放按键，同一键只在最后一个使用它的音符结束后释放。
- 映射事件改用不丢弃事件的队列；收到 Ctrl+C 时在退出前释放仍按住的键。
- 修复 `note_to_pitch` 对 MIDI 音符 0–11 的 `u8` 下溢 panic，并修正内置 `midi_config_8kar.json` 中无效的小写键名 `"v"`。

### Removed

- 删除没有退出码断言的根目录调试脚本 `test-cli.ps1`，改由 Cargo 集成测试覆盖 CLI 行为。
- 删除 `docs/aicg/` 生成式过程稿与 `docs/01`–`docs/07` 重复/失真指南，内容收敛到 README 与单一配置格式文档。
- 删除复制整套旧实现的 `examples/ajm.rs`、`examples/cli.rs` 及对应 Cargo example 声明；CLI 由真实二进制与集成测试覆盖。
