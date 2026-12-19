# Osynic MIDI

[![CI](https://github.com/Osynicite/osynic_midi/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_midi/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_midi)](https://crates.io/crates/osynic_midi)
[![docs.rs](https://img.shields.io/docsrs/osynic_midi)](https://docs.rs/osynic_midi)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README_EN.md) · 中文

`osynic_midi` 是一个把 MIDI 输入音符映射为键盘按键的 Rust 库和命令行工具，二进制名为 `osynic-midi`。
它面向需要用 MIDI 键盘控制其他桌面程序的场景。本项目不是 osu! 或其他游戏的官方项目，也不提供 MIDI 输出、图形界面或后台服务。

## 支持范围

| 能力 | Rust 库 | CLI | 说明 |
| --- | --- | --- | --- |
| MIDI 输入音符 → 键盘按键 | 支持 | 支持 | 按设备名称连接一个 MIDI 输入端口，需要系统允许模拟键盘输入 |
| Notes 模式 | 支持 | 支持 | 将 0–127 的 MIDI 音符映射到键名 |
| Octaves 模式 | 支持 | 支持 | 使用标准八度 `-1..=9` 和 12 个规范音名 |
| 力度阈值 | 支持 | 支持 | 取值 0–127；低于阈值的 Note On 及其 Note Off 都被忽略 |
| 配置创建与本地配置 | 交互式接口 | 支持 | `create` 写入当前工作目录下的 `configs/`，`load-local` 读取任意 JSON 路径 |
| 内置配置 | 读取 | 读取 | `configs/` 下有 14 个示例配置，均通过加载校验 |
| MIDI 输出、图形界面、WebAssembly | 不支持 | 不支持 | 不在当前范围内 |

测试与 CI 使用合成 MIDI 消息和配置，不连接实体 MIDI 设备，也不向桌面注入按键。CI 在 Ubuntu 和 Windows 上编译并运行测试；
Linux 构建需要 ALSA 开发包。实体设备、操作系统输入注入以及 macOS 运行时行为没有自动化端到端验证，不能把“可编译”理解为“已在所有平台验证”。

## 安装

crates.io 上最后发布的版本是 `0.1.0`；本仓库默认分支中的修复尚未发布。需要本文描述的行为时，从源码安装：

```bash
git clone https://github.com/Osynicite/osynic_midi.git
cd osynic_midi
cargo install --path . --locked
```

要求 Rust 1.85.0 及以上（edition 2024）。Ubuntu/Debian 编译前需要 `sudo apt-get install libasound2-dev pkg-config`。
作为库使用默认分支（该写法不固定提交；可复现构建请固定到已审计的 commit）：

```toml
[dependencies]
osynic_midi = { git = "https://github.com/Osynicite/osynic_midi", default-features = false }
```

## Rust 快速开始

下面的示例只读取配置并查询映射，不连接 MIDI 设备，也不注入按键：

```rust,no_run
use osynic_midi::{Config, MappingMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load("configs/midi_config.json")?;
    let key = config.get_key_for_note(60, &MappingMode::Notes);
    println!(
        "threshold={}, C4={:?}",
        config.velocity_threshold, key
    );
    Ok(())
}
```

可运行示例见 [examples/lib_usage.rs](examples/lib_usage.rs)，使用 `cargo run --example lib_usage --locked` 启动。
真实 MIDI 会话由 `start_mapping` 启动，具体参数见 [docs.rs](https://docs.rs/osynic_midi)。

## CLI 快速开始

```bash
osynic-midi list-configs
osynic-midi list-devices
osynic-midi start
osynic-midi start --config configs/midi_config.json --mode notes
osynic-midi load-local --config /path/to/config.json --mode octaves
osynic-midi create
```

不带参数运行 `osynic-midi` 时显示交互式主菜单。`start` 不带 `-c/-m` 时会询问配置和模式；提供 `-c` 和/或 `-m` 会跳过对应提示，
但 MIDI 设备始终通过交互式列表选择。`-m` 只接受 `notes` 或 `octaves`（不区分大小写），其他值会报错并以非零状态退出。
`load-local` 使用任意路径的 JSON 配置；`create` 在当前工作目录创建新的映射文件。

## 使用约定

- 配置文件是 JSON，包含 `mapping_mode`（可选，`"notes"` 或 `"octaves"`）、`octaves`、`velocity_threshold` 和 `note_mappings`。
  字段细节与完整示例见 [配置格式](docs/configuration.md)。
- 加载时会校验力度阈值、音符键 `0–127`、八度键 `"-1"`–`"9"`、规范音名和键名；两张映射表都会被检查，不合法配置直接报错。
- 支持且区分大小写的键名包括 `A`–`Z`、`, . / ; ' [ ] \ - =`、`Space`、`Left`、`Right` 和 `RAlt`；不支持小写字母或 `Key_A` 等写法。
- MIDI Note On/Off 按状态高 4 位识别，支持全部 16 个通道；velocity 为 0 的 Note On 按 Note Off 处理，其他消息和畸形数据被忽略。
- 映射器按活动音符跟踪按键：同一键被多个音符使用时，只在最后一个音符结束后释放；退出时释放仍由映射器按住的键。
- 一次会话只连接一个输入设备，按端口名称精确匹配。找不到配置或设备、配置无效、键盘注入失败时返回错误，不会静默成功。

## 开发

在仓库根目录执行，CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked
cargo check --no-default-features --all-targets --locked
```

MSRV 任务另外执行 `cargo +1.85.0 test --all-features --locked` 与无默认 feature 检查。测试不连接 MIDI 设备，无需额外硬件设置；真实 MIDI 数据不应提交。

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 发布流程：[RELEASING.md](RELEASING.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- Rust API：[docs.rs/osynic_midi](https://docs.rs/osynic_midi)

## 致谢与许可

项目使用 [midir](https://github.com/Boddlnagg/midir) 读取 MIDI、[enigo](https://github.com/enigo-rs/enigo) 模拟键盘输入，并依赖
[tokio](https://github.com/tokio-rs/tokio)、[inquire](https://github.com/mikaelmello/inquire) 与
[clap](https://github.com/clap-rs/clap)。本项目的许可证文本见 [LICENSE](LICENSE)，以 MIT License 开源。
