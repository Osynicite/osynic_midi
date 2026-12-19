# Contributing to Osynic MIDI

感谢你愿意改进这个项目。本文覆盖开发环境、质量门禁和提交要求；使用编码 Agent 时也请先读
[AGENTS.md](AGENTS.md)。

## 开发环境

- Rust 1.85.0 或更高版本（项目 MSRV 为 1.85.0，edition 2024）。
- Ubuntu/Debian 需要 `libasound2-dev` 与 `pkg-config`；Windows 使用默认 MSVC 工具链即可。
- 不需要真实 MIDI 设备或虚拟 MIDI 端口来运行测试与 Clippy。
- 推荐安装 `actionlint`，修改 `.github/workflows/` 后用它检查 YAML 与表达式。

```bash
git clone https://github.com/Osynicite/osynic_midi.git
cd osynic_midi
git switch -c fix/short-description
```

## 提交前检查

在仓库根目录执行，CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked
cargo check --no-default-features --all-targets --locked
```

MSRV job 另外执行：

```bash
cargo +1.85.0 test --all-features --locked
cargo +1.85.0 check --no-default-features --all-targets --locked
```

修改 workflow 后运行 `actionlint .github/workflows/*.yml`。Windows 上运行同样的 Cargo 命令；如果无法在本机验证实体 MIDI 输入或 macOS 运行时，请在 PR 中明确写出，不要声称已经验证。

## 测试与夹具

- 新功能或 bug 修复必须带测试；MIDI 决策与配置校验使用 `tests/` 下的纯函数/合成数据测试。
- 不依赖真实 MIDI 设备、网络、当前日期或桌面键盘注入；CLI 集成测试通过隔离的子进程和 `Stdio::null()` 运行。
- 临时配置写到 `CARGO_TARGET_TMPDIR` 等测试目录，不提交生成的报告、日志或 `target/`。
- MIDI 测试覆盖全部通道、velocity 0、错误长度、非 Note 状态、越界数据、阈值过滤、重复 Note On、共享键与退出释放。
- 配置测试覆盖 Notes/Octaves、非法阈值与音符、八度 `"-1"`/`"9"` 边界、规范音名与合法/非法键名；所有 `configs/*.json` 必须能加载。
- 真实设备消息、用户按键记录或含个人信息的日志**不要**作为 Issue 附件、测试夹具或提交内容。

## 报告 Issue

使用仓库的 Issue 表单，提供版本/commit、环境、最小复现、预期结果与实际结果，并先搜索已有 Issue。
MIDI 问题优先提供合成的 3 字节消息和配置片段；不要上传包含个人信息或凭据的数据。

## Pull Request

- 一个 PR 聚焦一个主题，并在描述中写 `Fixes #<issue>` / `Closes #<issue>`。
- 说明行为变化、兼容性影响与你实际执行过的验证命令；硬件或平台未验证项要明确列出。
- 保持公共 API 兼容；必须破坏兼容时，在 PR 描述和 [CHANGELOG.md](CHANGELOG.md) 中说明。
- 等待 fmt、Clippy、测试、doc tests、MSRV 与 Windows 各任务通过且无未解释注解后再合并。
- 不提交 `target/`、生成报告或私人数据；不改写历史版本来掩盖已发布状态。

## 发布版本

发布由维护者控制，流程见 [RELEASING.md](RELEASING.md)。普通 PR 不会发布，Tag 推送才会运行 Release 打包；不要本地执行 `cargo publish` 或创建正式 tag。发布前必须由维护者指定版本并确认真实发布授权。

## 代码风格

- 运行 `cargo fmt`；保持 `cargo clippy --all-targets --all-features --locked -- -D warnings` 通过，不加全局 allow。
- 面向不可信 MIDI/配置输入返回错误或 `None`，避免 panic、未检查算术与吞掉锁错误。
- 新增公开类型/函数应有简洁 rustdoc；行为和约束说明优先写清单与可复现证据。
- 不提交性能数字，除非附带可复现的基准方法与环境说明。
- 文档只描述实际 API 和已验证命令；`README_EN.md` 是 `README.md` 的同序镜像，并由 doctest 编译检查。

## License

提交贡献即表示你同意按仓库的 [MIT License](LICENSE) 授权你的贡献。
