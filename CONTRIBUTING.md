# 贡献指南

感谢你对智验助手的关注！本文档说明如何提交 Issue、Pull Request 以及本地开发时需要遵守的规范。

参与本项目即表示你同意遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 目录

- [报告问题](#报告问题)
- [功能建议](#功能建议)
- [开发环境](#开发环境)
- [提交 Pull Request](#提交-pull-request)
- [代码规范](#代码规范)
- [提交信息规范](#提交信息规范)
- [许可证](#许可证)

## 报告问题

提交 Issue 前，请先搜索现有 Issue，避免重复。

一个合格的 Bug 报告应包含：

1. **环境信息**：操作系统及版本、应用版本、Node.js / Rust 版本（如与构建相关）。
2. **复现步骤**：从启动应用开始，尽可能具体地描述操作。
3. **预期行为**：你认为应该发生什么。
4. **实际行为**：实际发生了什么；如有错误提示，请附上完整文字或截图。
5. **测试文件特征**（如适用）：文件大小、文件数量、路径是否包含中文或超长路径、是否为网络盘等。

请勿在 Issue 中粘贴真实敏感文件内容或完整个人路径。可以用 `C:\path\to\file` 之类的占位路径代替。

## 功能建议

功能建议请说明：

- 你希望解决的问题或使用场景；
- 期望的交互方式或结果；
- 是否有可参考的同类工具实现。

维护者会根据通用性、实现成本和产品定位评估是否采纳。

## 开发环境

```bash
# 安装依赖
npm install

# 启动桌面开发模式
npm run tauri:dev

# 仅启动前端
npm run dev
```

需要 Node.js ≥ 20.19、Rust ≥ 1.77.2，以及对应平台的 Tauri 系统依赖（Windows 需 WebView2 与 MSVC Build Tools）。

## 提交 Pull Request

1. 先通过 Issue 讨论较大的改动，避免重复劳动。
2. Fork 仓库并从 `main` 创建分支，分支名建议使用 `feat/xxx`、`fix/xxx`、`docs/xxx`。
3. 保持改动聚焦：一个 PR 只做一件事，避免混入无关格式化或重构。
4. 提交前在本地完成以下检查：

```bash
npm run format:check          # 前端格式
npm run build                 # 类型检查 + 前端构建
cd src-tauri
cargo fmt --check             # Rust 格式
cargo clippy --all-targets -- -D warnings
cargo test
```

5. 在 PR 描述中说明：改动内容、关联 Issue、验证方式（如何测试过）、是否影响界面或导出格式。
6. 涉及行为的改动请同步更新 `CHANGELOG.md` 的 `[Unreleased]` 部分；涉及使用方式或配置的改动请同步更新 `README.md`。
7. 提交 PR 后请及时回应评审意见。若长时间未回复，维护者可能会关闭 PR。

## 代码规范

- **前端**：Vue 3 `<script setup lang="ts">` + TypeScript，2 空格缩进、无分号、单引号，遵循仓库根目录 `.prettierrc.json`。使用 `npm run code-format` 自动格式化。
- **Rust**：使用 `cargo fmt` 默认格式；`cargo clippy --all-targets -- -D warnings` 必须通过。
- **类型**：不要使用 `any` 绕过类型检查；前后端共享结构需同步修改 `src/types/index.ts` 与 Rust 侧 `serde` 定义。
- **错误处理**：面向用户的错误信息使用简体中文；不要将 panic、原始系统错误直接暴露到界面。
- **调试代码**：禁止提交 `console.log`、`debugger`、`dbg!`、临时测试文件或本地绝对路径。
- **性能**：涉及大文件或大量文件的逻辑，请保持流式读取与事件节流，避免阻塞 UI 线程。
- **依赖**：新增依赖需说明用途，优先选择维护活跃、许可证兼容（MIT / Apache-2.0 等）的库。

## 提交信息规范

推荐使用 [Conventional Commits](https://www.conventionalcommits.org/zh-hans/) 风格：

```text
<type>(<scope>): <简短说明>

<可选正文>

<可选脚注>
```

常用 `type`：

| type       | 用途             |
| ---------- | ---------------- |
| `feat`     | 新功能           |
| `fix`      | 缺陷修复         |
| `docs`     | 文档变更         |
| `refactor` | 不改变行为的重构 |
| `perf`     | 性能优化         |
| `test`     | 测试相关         |
| `build`    | 构建或依赖变更   |
| `chore`    | 其他杂项         |

示例：

```text
feat(export): CSV 导出增加 UTF-8 BOM 选项

fix(scanner): 跳过权限不足的目录项而不是中断扫描
```

## 许可证

向本项目提交贡献，即表示你同意你的贡献在 [MIT License](LICENSE) 下发布。
