# AGENTS — 给 AI 助手的项目指引

## 项目概述

`rust-tauri-chplus-ide` 是一个中文编程语言 CH+ 的桌面 IDE。
前端使用 Svelte 4 + Vite，桌面壳使用 Tauri 1.x（Rust 后端），编辑器内核为 CodeMirror 6。

## 技术栈

| 层 | 技术 | 关键库 |
|---|---|---|
| 桌面壳 | Tauri 1.x | `tauri`, `tauri-build` |
| 前端框架 | Svelte 4 | `svelte` |
| 构建工具 | Vite 5 | `vite`, `@sveltejs/vite-plugin-svelte` |
| 编辑器 | CodeMirror 6 | `@codemirror/view`, `@codemirror/state` 等 |
| 后端语言 | Rust | `serde`, `tokio`, `walkdir`, `regex`, `chrono`, `notify` |

## 目录结构

```
rust-tauri-chplus-ide/
├── src/                    # Svelte 前端
│   ├── App.svelte          # 主组件（布局、菜单事件、文件操作）
│   ├── main.ts             # 入口（挂载 App、macOS 平台检测）
│   ├── components/
│   │   ├── MenuBar.svelte  # 窗口内菜单栏
│   │   ├── Editor.svelte   # CodeMirror 编辑器封装
│   │   ├── FileTree.svelte # 文件树
│   │   ├── OutputPanel.svelte  # 输出面板
│   │   ├── StatusBar.svelte    # 底部状态栏
│   │   ├── FindReplace.svelte  # 查找替换
│   │   ├── SettingsDialog.svelte  # 设置对话框
│   │   └── HelpDialog.svelte     # 帮助对话框
│   ├── editor/
│   │   ├── codemirror.ts   # CodeMirror 视图创建/主题更新
│   │   └── chplus-syntax.ts # CH+ 语法高亮
│   ├── lib/
│   │   ├── store.ts        # Svelte stores
│   │   └── types.ts        # TypeScript 类型定义
│   └── styles/
│       └── global.css      # 全局样式
├── src-tauri/              # Rust 后端
│   └── src/
│       ├── lib.rs          # Tauri 命令注册 + 原生 macOS 菜单
│       ├── main.rs         # 入口，调用 lib::run()
│       ├── editor.rs       # 文件读写
│       ├── highlighter.rs  # 关键字文档数据
│       ├── project.rs      # 目录列表/项目文件遍历
│       ├── runner.rs       # 执行 .ch 文件
│       ├── search.rs       # 文件内搜索
│       └── settings.rs     # 设置持久化
├── package.json
└── LICENSE
```

## 关键约定

### 命名规范
- 项目名: `rust-tauri-chplus-ide`（语言-框架-项目名）
- Rust crate 名: `rust_tauri_chplus_ide`（下划线版）
- TypeScript 接口名: PascalCase（如 `KeywordInfo`, `TabFile`）
- Svelte 组件名: PascalCase（如 `MenuBar.svelte`）
- 函数/变量: camelCase（如 `handleMenuAction`, `openFileDialog`）

### 菜单结构（macOS 原生 + 窗口内保持一致）

```
CH+ 中文编辑器   文件      编辑    运行    帮助
├─ 关于 CH+     ├─ 新建 ⌘N ├─ 查找 ⌘F ├─ 运行 F5 ├─ CH+ 帮助 F1
├─ 设置... ⌘,   ├─ 打开 ⌘O │
├─ 退出 ⌘Q      ├─ 关闭 ⌘W │
                ├─ 保存 ⌘S │
                └─ 另存为   │
```

### macOS 特殊处理
- 第一个 Submenu 自动成为应用名菜单（显示在屏幕顶部）
- `user-select: none` 通过 `.menu-bar *` 后代选择器设置（非继承属性）
- macOS 平台检测：`navigator.platform` → `document.body.classList.add('macos')`
- 对话框 X 关闭按钮位置：macOS 左 / 其他右

### Tauri 命令
所有后端功能通过 `#[tauri::command]` 暴露，前端用 `invoke()` 调用。
菜单事件通过 `window.emit("menu-event", actionName)` 转发到前端。

### 样式
- 纯 CSS（无 Tailwind 等框架）
- CSS 变量定义在 `:root` / `body.ide-dark`
- `user-select` 不是继承属性，必须直接作用在目标元素上

## 测试

```bash
cd rust-tauri-chplus-ide
npm run tauri dev    # 开发模式
npm run tauri build  # 生产构建
```

## 已知问题

- 菜单文字选中问题（user-select: none 在 WKWebView 中不完全生效）
