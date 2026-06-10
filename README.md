<div align="center">

# 🛠️ Lightweight Toolkit

**一款轻量级桌面效率工具集**

剪贴板历史 · 待办清单 · 闪念胶囊 · 番茄钟 · 本地音乐

[![Rust](https://img.shields.io/badge/Rust-1.96+-orange?logo=rust)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2.x-blue?logo=tauri)](https://v2.tauri.app/)
[![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte)](https://svelte.dev/)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

</div>

---

## ✨ 功能概览

| 模块 | 快捷键 | 功能描述 |
|:---:|:---:|:---|
| 📋 **剪贴板历史** | `Alt+V` | 自动记录最近 100 条文本/URL/文件路径，支持 FTS 全文搜索、模糊匹配、置顶、一键粘贴 |
| ✅ **待办清单** | `Alt+D` | 轻量待办管理：优先级标记（低/中/高）、截止日期、完成状态切换、拖拽排序、过滤与搜索 |
| 💡 **闪念胶囊** | `Alt+N` | 按下快捷键即可记录灵感，支持标签分类、导出 Markdown、推送到自定义 API |
| 🍅 **番茄钟** | `Alt+T` | 系统托盘常驻，自定义专注/休息时长，自动切换长短休息，每日统计，提示音 |
| 🎵 **本地音乐** | `Ctrl+5` | 扫描本地音乐文件夹，支持 mp3/flac/wav/ogg，播放/暂停、上一首/下一首、随机/循环、音量与进度调节 |

> 音乐模块仅在窗口内通过侧边栏或 `Ctrl+5` 切换，**未绑定全局快捷键**；其余四个模块均可通过 `Alt+*` 全局唤起。

## 📸 界面预览

```
┌──────────────────────────────────────────────────┐
│  🛠️ Lightweight Toolkit                    —  ×  │
├──┬───────────────────────────────────────────────┤
│📋│  🔍 搜索剪贴板历史...                  🗑️    │
│✅│─────────────────────────────────────────────│
│💡│  📝 Hello World                          text │
│🍅│     2分钟前                                     │
│🎵│  🔗 https://github.com/tauri-apps/tauri    url │
│  │     15分钟前                                    │
│  │  📁 D:\Projects\my-app\src\main.rs    filepath│
│  │     1小时前                              📌    │
│  │─────────────────────────────────────────────│
│  │       共 42 条记录 · ↑↓ 导航 · Enter 粘贴       │
└──┴───────────────────────────────────────────────┘
```

## 🏗️ 技术栈

| 层次 | 技术 | 说明 |
|:---:|:---|:---|
| **框架** | [Tauri 2.x](https://v2.tauri.app/) | Rust 后端 + WebView 前端，原生系统集成 |
| **前端** | [Svelte 5](https://svelte.dev/) + TypeScript | 编译时框架，运行时几乎为零 |
| **UI** | [daisyUI 5](https://daisyui.com/) + [Tailwind CSS 4](https://tailwindcss.com/) | 轻量组件库 + 原子化 CSS |
| **存储** | [SQLite](https://www.sqlite.org/) (rusqlite) | 单文件数据库，WAL 模式，FTS5 全文搜索 |
| **构建** | [Vite 8](https://vite.dev/) | 极快的 HMR 开发体验 |

### 为什么选择 Tauri 而不是 Electron？

| | Lightweight Toolkit | Electron 同类工具 |
|:---|:---|:---|
| 安装包大小 | **~15 MB** | ~150 MB |
| 运行内存 | **~33 MB** | ~200+ MB |
| 启动速度 | **< 1.5s** | 3-5s |
| 系统集成 | Rust 原生 API | Node.js 桥接 |

## 📁 项目结构

```
lightweight-toolkit/
├── src/                              # Svelte 5 前端
│   ├── App.svelte                    # 主窗口：面板路由 + 全局事件
│   ├── main.ts                       # 入口
│   ├── lib/
│   │   ├── components/
│   │   │   ├── ClipboardPanel        # 剪贴板面板：搜索、置顶、一键粘贴
│   │   │   ├── TodoPanel             # 待办清单：优先级、截止日期、过滤、编辑
│   │   │   ├── NotePanel             # 闪念胶囊：输入、标签、导出、API 推送
│   │   │   ├── TimerPanel            # 番茄钟：圆形进度、统计、设置
│   │   │   ├── MusicPanel            # 本地音乐：文件夹扫描、播放控制、列表
│   │   │   ├── Sidebar               # 侧边栏导航
│   │   │   ├── TitleBar              # 无边框自绘标题栏（含主题切换）
│   │   │   └── ToastContainer        # 全局通知
│   │   ├── icons/                    # SVG 图标组件（24 个）
│   │   ├── stores/index.ts           # Svelte stores（面板状态/计时器/通知/主题）
│   │   └── utils/
│   │       ├── tauri.ts              # 39 个 Tauri IPC 命令封装
│   │       └── fuzzy.ts              # 模糊搜索 + 工具函数
│   └── styles/global.css             # 全局样式
│
├── src-tauri/                        # Rust 后端
│   ├── Cargo.toml                    # Rust 依赖
│   ├── tauri.conf.json               # Tauri 应用配置
│   ├── build.rs                      # Tauri 构建脚本
│   ├── src/
│   │   ├── main.rs                   # Windows 入口
│   │   ├── lib.rs                    # 核心入口：插件注册 + 快捷键 + 托盘 + 单实例
│   │   ├── db/
│   │   │   ├── mod.rs                # SQLite 连接管理 + 数据模型
│   │   │   └── migrations/
│   │   │       ├── 001_init.sql      # 建表、FTS5 索引、触发器、默认设置
│   │   │       ├── 002_todo.sql      # 待办清单表、索引
│   │   │       └── 003_fts_triggers.sql  # FTS 同步触发器补全
│   │   ├── services/                 # 业务逻辑层
│   │   │   ├── clipboard.rs          # 剪贴板监听 (arboard, 300ms 轮询)
│   │   │   ├── todo.rs               # 待办清单：CRUD、排序、状态切换
│   │   │   ├── note.rs               # 闪念笔记：CRUD、Markdown 导出、API 推送
│   │   │   ├── timer.rs              # 番茄钟：倒计时、提示音 (rodio)、会话统计
│   │   │   └── music.rs              # 本地音乐：专用音频线程 + rodio、扫描/播放控制
│   │   └── commands/                 # Tauri IPC 命令层（39 个命令）
│   │       ├── clipboard_cmd.rs      # 剪贴板命令（8 个，含图片读取）
│   │       ├── todo_cmd.rs           # 待办命令（6 个）
│   │       ├── note_cmd.rs           # 笔记命令（7 个）
│   │       ├── timer_cmd.rs          # 番茄钟命令（7 个）
│   │       ├── music_cmd.rs          # 音乐命令（8 个）
│   │       └── widget_cmd.rs         # 设置/退出命令（3 个）
│   └── icons/                        # 应用图标（自动生成）
│
├── index.html                        # Vite HTML 入口
├── vite.config.ts                    # Vite 配置（$lib 别名）
├── svelte.config.js                  # Svelte 预处理配置
├── tsconfig.json                     # TypeScript 配置
└── package.json                      # 前端依赖与脚本
```

## 🚀 快速开始

### 环境要求

| 工具 | 最低版本 |
|:---|:---|
| [Rust](https://www.rust-lang.org/tools/install) | 1.96+ |
| [Node.js](https://nodejs.org/) | 18+ |
| [npm](https://www.npmjs.com/) | 9+ |

> **Windows 用户**：需要安装 [Microsoft Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)（确保勾选 "C++ build tools" 工作负载）

### 安装 & 开发

```bash
# 1. 克隆项目
git clone <your-repo-url>
cd lightweight-toolkit

# 2. 安装前端依赖
npm install

# 3. 开发模式（Vite HMR + Rust 热重载）
npm run tauri dev
```

开发模式下，前端运行在 `http://localhost:1420`，Rust 后端自动编译并启动窗口。

### 构建发布

```bash
# 构建 Release 版本
npm run tauri build

# 输出位置
# Windows: src-tauri/target/release/lightweight-toolkit.exe (~15MB)
# 安装包:  src-tauri/target/release/bundle/
```

### 直接运行（无需安装前端工具链）

如果已经编译过，可以直接运行二进制：

```bash
# 开发构建
./src-tauri/target/debug/lightweight-toolkit.exe

# 发布构建
./src-tauri/target/release/lightweight-toolkit.exe
```

## ⌨️ 快捷键

### 全局快捷键（应用窗口隐藏时也可用）

| 快捷键 | 功能 |
|:---:|:---|
| `Alt + V` | 打开剪贴板历史面板 |
| `Alt + D` | 打开待办清单面板 |
| `Alt + N` | 打开闪念胶囊 |
| `Alt + T` | 打开番茄钟面板 |

> 音乐面板未绑定全局快捷键，请用窗口内的侧边栏或 `Ctrl+5` 切换。

### 窗口内快捷键

| 快捷键 | 功能 |
|:---:|:---|
| `Esc` | 隐藏窗口到系统托盘 |
| `Ctrl + 1~5` | 切换面板（剪贴板/待办/闪念/番茄钟/音乐） |
| `↑` / `↓` | 列表导航 |
| `Enter` | 执行（粘贴/搜索/选择） |

## 🗄️ 数据存储

所有数据存储在 SQLite 单文件数据库中：

- **路径**: `%APPDATA%/com.lightweight-toolkit.app/data.db`
- **模式**: WAL (Write-Ahead Logging)，支持并发读写
- **搜索**: FTS5 全文搜索 + Unicode 分词（支持中文）

### 数据表结构

| 表名 | 用途 | 特殊功能 |
|:---|:---|:---|
| `clipboard` | 剪贴板历史 | 自动识别 URL/文件路径、置顶免清理 |
| `todos` | 待办清单 | 优先级分类（低/中/高）、截止日期、拖拽排序 |
| `flash_notes` | 闪念笔记 | 标签分类、导出状态追踪 |
| `pomodoro_sessions` | 番茄钟记录 | 每日统计、完成状态追踪 |
| `settings` | 键值设置 | 全部应用配置（主题、时长、音乐文件夹等） |

> 音乐播放状态为内存态（不落库），但扫描目录、音量、随机/循环等偏好保存在 `settings` 表中。

## 🔧 核心依赖

### Rust (Cargo)

| Crate | 用途 |
|:---|:---|
| `tauri 2` | 应用框架、窗口管理、系统托盘 |
| `tauri-plugin-global-shortcut` | 全局快捷键注册 |
| `tauri-plugin-clipboard-manager` | 剪贴板读写 |
| `rusqlite` | SQLite 嵌入式数据库 |
| `arboard` | 跨平台剪贴板监听 |
| `image` + `base64` + `sha2` | 剪贴板图片读取与编码 |
| `rodio` | 音频播放（番茄钟提示音 + 本地音乐） |
| `reqwest` | HTTP 客户端（笔记 API 推送） |
| `tokio` | 异步运行时 |
| `chrono` | 时间处理 |
| `uuid` | 唯一标识符生成 |

### Frontend (npm)

| Package | 用途 |
|:---|:---|
| `svelte 5` | 响应式 UI 框架 |
| `@tauri-apps/api` | Tauri 前端 IPC 接口 |
| `tailwindcss 4` + `daisyui 5` | 样式系统 |
| `vite 8` | 构建工具 |

## 🎨 自定义配置

### 主题切换

标题栏内置亮色/暗色主题切换按钮，主题偏好自动保存到数据库，重启后恢复。

### 番茄钟设置

在番茄钟面板中点击 ⚙️ 可调整：

- 专注时长（默认 25 分钟）
- 短休息时长（默认 5 分钟）
- 长休息时长（默认 15 分钟）
- 长休息间隔（每 N 个番茄后长休息，默认 4）

### 剪贴板设置

支持修改最大记录数（默认 100 条），置顶的记录不会被自动淘汰。

### 本地音乐

在音乐面板选择本地音乐文件夹后，应用会扫描其中的音频文件（mp3/flac/wav/ogg/oga，非递归）并按文件名排序生成播放列表。支持：

- 播放 / 暂停 / 恢复 / 停止
- 上一首 / 下一首、随机播放 / 循环模式
- 音量调节（默认 0.7）、进度跳转

扫描目录、音量、随机/循环等偏好会持久化，重启后恢复。

### 闪念胶囊 API 推送

配置自定义 API 端点后，可将笔记一键推送到指定服务（如 Notion API、自建服务器等）。

## 🏛️ 架构设计

```
┌─────────────────────────────────────────────┐
│              用户交互层                       │
│  Alt+V  Alt+D  Alt+N  Alt+T   (Ctrl+1~5)   │
└────┬────────┬────────┬───────┬───────┬──────┘
     │        │        │       │       │
┌────▼────────▼────────▼───────▼───────▼──────┐
│         Tauri Global Shortcut               │
│    (tauri-plugin-global-shortcut)            │
└────────────────┬────────────────────────────┘
                 │ emit("switch-panel", ...)
┌────────────────▼────────────────────────────┐
│           WebView (Svelte 5)                │
│                                             │
│  ┌─────────┐ ┌──────┐ ┌──────┐ ┌──────┐   │
│  │Clipboard│ │ Todo │ │ Note │ │Timer │   │
│  │ Panel   │ │Panel │ │Panel │ │Panel │   │
│  └────┬────┘ └──┬───┘ └──┬───┘ └──┬───┘   │
│  ┌────┴──────────┐                          │
│  │  Music Panel  │                          │
│  └────┬──────────┘                          │
└───────┼──────────┼────────┼────────┼───────┘
        │   invoke() IPC 命令   │        │
┌───────▼──────────▼────────▼────────▼───────┐
│           Command Layer (39 命令)           │
│  clipboard_cmd · todo_cmd · note_cmd        │
│  timer_cmd   · music_cmd · widget_cmd       │
└───────┬──────────┬────────┬────────┬───────┘
        │          │        │        │
┌───────▼──────────▼────────▼────────▼───────┐
│           Service Layer                     │
│  clipboard · todo · note · timer · music    │
└───────┬──────────────────────────┬─────────┘
        │                          │
┌───────▼──────────┐  ┌───────────▼──────────┐
│   System APIs    │  │   SQLite (rusqlite)   │
│ · arboard       │  │   · FTS5 全文搜索      │
│ · rodio (音频)   │  │   · WAL 模式          │
│ · reqwest (HTTP) │  │   · 触发器自动同步     │
└─────────────────┘  └────────────────────────┘
```

### 设计原则

1. **单窗口架构**：所有面板共享一个 WebView，通过前端路由切换，内存占用最小
2. **托盘常驻**：窗口关闭不退出，最小化到系统托盘，随时通过快捷键唤醒
3. **前后端分离**：前端通过 `invoke()` 调用后端命令，后端通过 `emit()` 推送事件
4. **零配置数据库**：首次启动自动创建 SQLite 数据库和表结构（含自动迁移），无需手动配置
5. **主题持久化**：亮色/暗色主题偏好自动保存，重启后恢复
6. **单实例运行**：通过本地端口探测实现单实例，重复启动会唤起已运行实例的窗口

## 📋 开发脚本

```bash
# 前端开发
npm run dev              # 启动 Vite 开发服务器
npm run build            # 构建前端到 dist/

# Tauri 开发
npm run tauri dev        # 启动开发模式（前端 + Rust 后端）
npm run tauri build      # 构建 Release 版本

# 代码检查
npm run check            # Svelte 类型检查
cd src-tauri && cargo check   # Rust 编译检查
cd src-tauri && cargo clippy  # Rust 代码 lint
```

## 📜 License

MIT License. 详见 [LICENSE](LICENSE) 文件。
