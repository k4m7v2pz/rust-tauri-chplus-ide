# CH+ 中文编辑器 — rust-tauri-chplus-ide

<div align="center">

中文编程语言 **CH+** 的桌面 IDE，基于 Rust + Tauri + Svelte 构建。

[![License](https://img.shields.io/badge/License-Unlicense-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.96+-orange.svg)]()
[![Tauri](https://img.shields.io/badge/Tauri-1.8-purple.svg)]()

</div>

---

## 简介

`rust-tauri-chplus-ide` 是 [CH+ 中文编程语言](https://github.com/abcdefgjh-li/chplus) 的桌面集成开发环境。提供语法高亮、代码编辑、文件管理、一键运行等功能。

> **注意：** 本项目是 CH+ 语言的非官方 IDE。CH+ 语言本身由 [abcdefgjh-li](https://github.com/abcdefgjh-li) 开发，官方仓库：[https://github.com/abcdefgjh-li/chplus](https://github.com/abcdefgjh-li/chplus)。

### 特性

- **中文语法高亮** — 完整支持 CH+ 语言的关键字、类型、函数高亮
- **文件浏览器** — 项目文件树导航，支持目录切换
- **多标签编辑** — CodeMirror 6 编辑器内核
- **一键运行** — 直接运行 `.ch` 文件并捕获输出
- **原生 macOS 菜单** — 支持 macOS 屏幕顶部菜单栏
- **跨平台** — macOS / Windows / Linux

---

## 快速开始

### 前置要求

- Rust 1.70+
- Node.js 18+
- macOS: Xcode Command Line Tools (`xcode-select --install`)
- Linux: `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`

### 运行

```bash
cd rust-tauri-chplus-ide
npm install
npm run tauri dev
```

### 构建

```bash
npm run tauri build
```

---

## 技术栈

| 层 | 技术 |
|---|---|
| 桌面壳 | [Tauri](https://tauri.app) 1.x |
| 视图 | [Svelte](https://svelte.dev) 4 |
| 构建 | [Vite](https://vitejs.dev) 5 |
| 编辑器 | [CodeMirror](https://codemirror.net) 6 |
| 后端语言 | Rust |
| 样式 | 纯 CSS（无框架） |

---

## 目录结构

```
rust-tauri-chplus-ide/
├── src/                  # Svelte 前端
│   ├── App.svelte        # 主组件
│   ├── main.ts           # 入口
│   ├── components/       # UI 组件
│   ├── editor/           # CodeMirror 集成
│   ├── lib/              # 工具库、类型
│   └── styles/           # 全局样式
├── src-tauri/            # Rust 后端
│   └── src/
│       ├── lib.rs        # 命令注册、菜单、入口
│       ├── main.rs       # 二进制入口
│       ├── editor.rs     # 文件读写
│       ├── highlighter.rs# 语法高亮数据
│       ├── project.rs    # 项目文件遍历
│       ├── runner.rs     # .ch 文件执行
│       ├── search.rs     # 文件搜索
│       └── settings.rs   # 设置持久化
├── package.json
└── LICENSE               # Unlicense
```

---

## 许可证

本项目使用 [AGPL v3.0 + Commons Clause 1.0](LICENSE) — 仅允许个人非商业用途。详见 [官方仓库许可](https://github.com/abcdefgjh-li/chplus/blob/main/LICENSE)。
