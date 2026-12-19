## 摘要

<!-- 这个 PR 解决了什么问题？有哪些关键实现选择？ -->

## 关联 Issue

<!-- 使用 Fixes #123 / Closes #123 让合并后自动关闭。 -->

Fixes #

## 改动类型

- [ ] Bug 修复
- [ ] 新功能
- [ ] 测试或开发基础设施
- [ ] 文档 / Agent 适配
- [ ] 依赖或构建更新

## 验证

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked`
- [ ] `cargo test --doc --all-features --locked`
- [ ] `cargo check --no-default-features --all-targets --locked`
- [ ] 运行时修改：已在 MSRV 1.85.0 上运行测试（`cargo +1.85.0 test --all-features --locked`）
- [ ] 修改 workflow：已运行 `actionlint .github/workflows/*.yml`
- [ ] 修改发布流程：已用 `workflow_dispatch`、`dry_run=true` 验证，不创建正式 tag/Release

补充验证或无法在本机运行的平台/硬件项目（必须如实列出）：

## 兼容性与文档

- [ ] 已说明公共 API、配置格式、MSRV、CLI 或 feature 行为的变化
- [ ] 已同步相关 README / rustdoc / `CHANGELOG.md`
- [ ] 没有提交真实 MIDI 输入记录、凭据、`target/` 或其他生成物 / 私人数据
- [ ] 未在未获维护者明确授权时执行 `cargo publish` 或创建正式 tag
