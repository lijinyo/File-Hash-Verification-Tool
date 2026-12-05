# 更新日志

本项目所有值得记录的变更都会写入此文件。

格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/) 规范。

## [Unreleased]

### 新增

- 暂无

### 变更

- 暂无

### 修复

- 暂无

## [0.1.0] - 2026-12-05

### 新增

- 首个开源版本。
- 单文件校验：支持选择文件并同时计算 MD5 与 SHA256。
- 文件夹递归批量校验：递归扫描目录、自动去重，跳过软链接、目录项与不可读取文件。
- 并发计算：按 CPU 核心数自动设置并发数（上限 8），支持手动指定 1–16 线程。
- 流式哈希：同一数据块同时喂给 MD5 与 SHA256 摘要器，可配置 8 KB–1 MB 读取缓冲区。
- 实时进度反馈：全局字节进度、当前并行文件、逐文件状态，支持中途取消。
- 异常隔离：单文件失败不影响整体任务，失败项单独标记。
- 结果表格：千级文件虚拟滚动，支持按文件名、大小排序。
- 哈希比对：自动识别 32 位 MD5 或 64 位 SHA256，逐行高亮匹配结果并支持筛选。
- 清单导出：TXT / CSV 导出，使用原生保存对话框；CSV 带 UTF-8 BOM，兼容 Excel 中文显示。
- 全窗口拖拽添加文件。
- 浅色 / 深色主题，原生标题栏同步切换。
- Tauri capabilities 最小权限配置：仅 dialog、剪贴板写入与窗口主题。
- Windows 长路径处理与规范化路径回退。
- Rust 单元测试：哈希结果、取消、递归扫描、CSV 转义。

[Unreleased]: https://github.com/lijinyo/File-Hash-Verification-Tool/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/lijinyo/File-Hash-Verification-Tool/releases/tag/v0.1.0
