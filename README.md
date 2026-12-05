# 智验助手（Zhiyan Hash）

> 轻量、高速的本地文件哈希校验工具，支持 MD5 / SHA256 双算法。所有计算均在本地完成，文件不会离开你的设备。

智验助手使用 **Rust + Tauri 2 + Vue 3 + TypeScript** 构建，面向需要批量校验文件完整性的开发者、运维人员和普通用户。无需上传、无需联网，选择一个文件或整个文件夹即可获得校验结果。

## 功能特性

- **单文件校验**：选择单个文件并计算 MD5 与 SHA256，结果即时展示。
- **文件夹递归批量校验**：选择文件夹后递归扫描全部文件，自动去重，跳过软链接、目录项与不可读取文件。
- **并发计算**：按 CPU 核心数自动设置并发数（上限 8），也可手动指定 1–16 线程；读取缓冲区支持 8 KB–1 MB 调节。
- **流式哈希**：同一份数据块同时喂给 MD5 与 SHA256 摘要器，大文件不会一次性读入内存。
- **哈希比对**：粘贴 32 位 MD5 或 64 位 SHA256 自动识别算法，逐行高亮匹配 / 不匹配，并支持按状态筛选。
- **实时进度**：全局字节级进度、当前处理文件、逐文件状态；支持中途停止，未完成项自动恢复为等待状态。
- **异常隔离**：单个文件读取失败、被占用或权限不足时仅标记该文件失败，不中断整体任务。
- **结果表格**：序号 / 文件名 / 大小 / MD5 / SHA256 / 状态 / 操作，千级文件虚拟滚动，支持按文件名、大小排序。
- **清单导出**：TXT / CSV 两种格式，使用原生保存对话框，可导出全部或当前筛选结果；CSV 带 UTF-8 BOM，Excel 可直接打开中文。
- **拖拽与主题**：支持全窗口拖拽添加文件；浅色 / 深色主题，原生标题栏同步切换。

## 技术栈

| 层     | 技术                                                     |
| ------ | -------------------------------------------------------- |
| 桌面壳 | Tauri 2.13                                               |
| 后端   | Rust 2021、rayon、walkdir、md-5、sha2、thiserror、anyhow |
| 前端   | Vue 3.5、TypeScript、Pinia 4、Vite 8                     |
| 插件   | dialog、clipboard-manager                                |
| 工程   | Prettier、EditorConfig、vue-tsc、Cargo test / clippy     |

## 环境要求

- **Node.js** ≥ 20.19（推荐 22 LTS）
- **Rust** ≥ 1.77.2，使用 stable 工具链
- **Tauri 系统依赖**：
  - Windows：WebView2 Runtime（Windows 10/11 通常已内置）、MSVC Build Tools（Visual Studio C++ 生成工具）
  - macOS：Xcode Command Line Tools
  - Linux：`webkit2gtk-4.1`、`libappindicator3`、`librsvg2-dev` 等，详见 [Tauri 前置依赖文档](https://tauri.app/start/prerequisites/)
- **Python 3 + Pillow**（可选）：仅在需要重新生成应用图标时使用

## 本地运行与打包

```bash
# 1. 克隆仓库
git clone https://github.com/lijinyo/File-Hash-Verification-Tool.git
cd zhiyan-hash

# 2. 安装前端依赖
npm install

# 3. 开发模式启动（同时启动 Vite 与 Tauri 窗口）
npm run tauri:dev

# 4. 仅构建前端产物
npm run build

# 5. 构建桌面安装包
npm run tauri:build
```

构建产物位置：

- 可执行文件：`src-tauri/target/release/`
- 安装包（NSIS / MSI / DMG / AppImage 等）：`src-tauri/target/release/bundle/`

> 仅调试界面时，可执行 `npm run dev` 在浏览器中启动 Vite 开发服务器；涉及文件系统、原生对话框和剪贴板的功能需要 Tauri 窗口环境。

### 校验与测试

```bash
# 前端类型检查 + 生产构建
npm run build

# 代码格式检查
npm run format:check

# Rust 单元测试
cd src-tauri && cargo test

# Rust 静态检查
cd src-tauri && cargo clippy --all-targets -- -D warnings
```

### 重新生成图标（可选）

```bash
python -m pip install pillow
python scripts/generate_icons.py
```

## 项目目录结构

```text
.
├─ src/                             # Vue 3 前端源码
│  ├─ components/                   # 顶栏、工具栏、拖拽区、比对面板、进度、表格、Toast
│  ├─ composables/useToast.ts       # 轻量 Toast 状态
│  ├─ stores/hashStore.ts           # Pinia：任务状态、事件订阅、扫描 / 校验 / 导出动作
│  ├─ styles/index.css              # 设计令牌与全局样式
│  ├─ types/index.ts                # 前后端共享类型
│  ├─ utils/                        # 格式化、剪贴板工具
│  ├─ App.vue                       # 页面骨架与全窗口拖拽
│  └─ main.ts                       # 应用入口
├─ src-tauri/                       # Tauri / Rust 后端
│  ├─ capabilities/default.json     # 最小权限：dialog、剪贴板写入、窗口主题
│  ├─ icons/                        # 应用图标
│  ├─ src/
│  │  ├─ file_scanner.rs            # 递归扫描、去重、过滤、长路径处理
│  │  ├─ hasher.rs                  # MD5 / SHA256 流式哈希
│  │  ├─ task_manager.rs            # rayon 并发、取消信号、进度事件
│  │  ├─ commands.rs                # Tauri 命令、TXT / CSV 导出
│  │  ├─ error.rs                   # thiserror 错误类型
│  │  ├─ lib.rs                     # Tauri Builder 与命令注册
│  │  └─ main.rs                    # 程序入口
│  ├─ Cargo.toml
│  ├─ Cargo.lock
│  └─ tauri.conf.json
├─ scripts/generate_icons.py        # 可选的图标再生成脚本
├─ .vscode/extensions.json          # 推荐的编辑器扩展
├─ index.html
├─ package.json
├─ tsconfig.json
├─ vite.config.ts
├─ CHANGELOG.md
├─ CONTRIBUTING.md
├─ CODE_OF_CONDUCT.md
└─ LICENSE
```

## 实现说明

### 流式哈希

`hasher::hash_file` 以可配置缓冲区重复 `read`，同一份数据块同时喂给 MD5 与 SHA256 摘要器。每个分块前后检查取消标记，停止请求最多阻塞一个缓冲区读取周期。

### 并发与进度

`task_manager` 使用固定线程数的 rayon 线程池并行处理文件，使用原子变量累计已处理字节、完成数和失败数。进度事件按 80 ms 节流，文件开始 / 结束时强制推送，避免大目录下高频 IPC 拖慢界面。

### 事件协议

| 事件               | 用途                           |
| ------------------ | ------------------------------ |
| `hash-file-start`  | 单文件开始计算                 |
| `hash-progress`    | 全局进度、当前并行文件         |
| `hash-file-result` | 单文件哈希结果或错误           |
| `hash-finished`    | 任务结束（完成 / 取消 / 异常） |

所有事件均携带 `taskId`，前端只处理当前任务的事件，避免旧任务事件污染状态。

### 长路径

Windows 下扫描阶段使用 `canonicalize` 得到 `\\?\` 规范化路径并单独保存为 `fsPath` 用于打开文件；展示与导出使用去掉 verbatim 前缀的可读路径，兼顾超长路径与界面可读性。

### 错误安全

所有任务线程中的互斥锁均从中毒状态恢复，任务线程外层使用 `catch_unwind` 兜底；命令统一返回可展示的中文错误字符串，不会将 panic 暴露到前端。

## 关联产品线

智验助手与同产品线的 **智压助手** 同属一套桌面工具套件。两者共享绿色主视觉、紧凑工具栏、Pinia 全局状态与 `@/` 路径别名等工程约定。

智压助手现有工程基于 Tauri 1 + Naive UI；本项目按新需求采用 Tauri 2 + 原生对话框 / 剪贴板插件，并将页面拆分为独立功能组件，后续可以直接迁入统一工具工作区，替换品牌入口与统一设置模块。

## 参与贡献

欢迎提交 Issue 与 Pull Request。提交前请阅读 [CONTRIBUTING.md](CONTRIBUTING.md)，并遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 更新日志

版本变更记录见 [CHANGELOG.md](CHANGELOG.md)。

## 许可证

本项目基于 [MIT License](LICENSE) 开源。
