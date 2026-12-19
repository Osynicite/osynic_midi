# 发布流程

本项目只包含 Rust crate 与 `osynic-midi` 二进制，没有 npm/WASM 包。当前 crates.io 上只有 `0.1.0`；
默认分支中的变更处于 [CHANGELOG.md](CHANGELOG.md) 的 `[Unreleased]`，不代表已经发布。版本号与发布必须由维护者明确指定。

## 流水线职责

- `.github/workflows/release.yml` 在 `v*` tag 推送时构建 Linux x86_64（GNU）、Windows x86_64（MSVC）和 macOS x86_64 归档，
  然后创建对应的 GitHub Release。
- macOS x86_64 构建固定使用 GitHub 托管的 `macos-15-intel` runner。它是 GitHub 最后一个 Intel macOS runner 镜像，
  官方公告可用至 2027-08；在此之前维护者需要评估迁移构建目标或停止发布该 macOS 产物。
- `workflow_dispatch` 默认 `dry_run=true`：只构建并上传 artifact，不创建 tag 或 Release。
- 发布 job 只有在 `refs/tags/v*` 上才会运行；手动在 tag 上以 `dry_run=false` 触发才可能创建 Release。在 `master` 上手动触发永远不会创建 Release。
- workflow 不会执行 `cargo publish`，也不会写入 crates.io。crates.io 发布是单独的人工步骤，需维护者明确授权后执行。

## 发布前

1. 由维护者指定新版本号；更新 `Cargo.toml` 的版本，并通过 Cargo 更新 `Cargo.lock`（不手改锁文件）。
2. 将 `CHANGELOG.md` 的 `[Unreleased]` 内容整理为新版本段和日期；同步 README 中关于已发布版本的说明。
3. 在默认分支运行完整质量门禁并通过，包括 fmt、全目标全特性 Clippy `-D warnings`、测试、doc tests、无默认 feature 检查、
   MSRV 1.85.0 与 Windows job；确认无未解释 annotations。
4. 确认没有真实 MIDI 数据、凭据或生成物进入提交。

## 先做 dry-run

在默认分支的干净提交上触发，并确认三个目标都成功、artifact 中包含 `osynic-midi`（Windows 为 `.exe`）：

```bash
gh workflow run release.yml --ref master -f dry_run=true
gh run list --workflow release.yml --limit 5
```

`dry_run=true` 时 Release job 必须显示 skipped，且不应出现新 tag 或 GitHub Release。在本地可用
`gh run view <run-id>` 查看各 job，再下载 artifact 核对归档内的二进制名。

## 正式发布

只有维护者明确要求真实发布时才执行：

```bash
git switch master
git pull --ff-only
git tag -a vX.Y.Z -m "vX.Y.Z"
git push origin vX.Y.Z
```

Tag 推送会触发三目标构建并创建 GitHub Release。发布后核对 Release 中的归档、二进制名称与目标提交，并确认工作区与默认分支同步。
如只需重新构建而不创建 Release，继续使用 `dry_run=true`；不要为了重跑而移动已有 tag。
crates.io 版本在独立授权下发布后，再核对 registry 页面与 docs.rs；本仓库不提供自动发布 crates.io 的工作流。
