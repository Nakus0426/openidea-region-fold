# Region Fold

[English](#english) | [中文](#中文)

## English

Fold or unfold all custom region comments in the active OpenIDEA editor, like VS Code's **Fold All Regions** / **Unfold All Regions**, without folding methods, classes or imports.

Plugin ID: `nakus0426.region-fold` · Plugin API: `^1.19` · License: MIT

### Commands

| Command | Title | Default shortcut |
| --- | --- | --- |
| `fold-all-regions` | `Region: Fold All Regions` | None (bind in Settings › Keymap) |
| `unfold-all-regions` | `Region: Unfold All Regions` | None |

Where to run them:
- **Find Action** (`Ctrl+Shift+A` / `⌘⇧A`) — search for `Region`.
- Editor **context menu › Region**.
- Main menu **Tools**.

### Supported markers

- `//region` … `//endregion`, `#region` … `#endregion`, and line-comment markers for 120 bundled language comment styles (`//`, `#`, `--`, `;`, …)
- `region` / `endregion` inside a single-line block comment (`/* region … */`, `<!-- region … -->`)
- `<editor-fold desc="…">` … `</editor-fold>`
- Nested regions are supported; unmatched markers are ignored. Mixed-mode files such as `.vue`, `.svelte` and `.astro` recognize both markup comments and JavaScript `//` comments in `<script>`.

### Why it needs `ide.commands` (high-risk capability)

OpenIDEA's WebAssembly plugin API (`editor` WIT interface) does not expose a direct fold/unfold function, and the built-in `code.foldAll` command folds every syntax block, not just custom regions. To fold **only** custom regions, the plugin:

1. Uses **`editor.read`** to read the active editor's text and current selections, locate region markers, and restore the caret afterwards.
2. Uses `TextEditor::set_selections` (no capability needed) to select the located region ranges, and calls `host::execute_command` (`ide.commands`) to run **only two built-in OpenIDEA actions**:
   - `code.foldSelection` — collapses non-empty selections (used for folding all regions).
   - `code.unfold` — expands folded ranges only, never collapses new ones (used for expanding all regions).

Selections are batched at most 1,000 at a time (the host limit). The plugin never edits file contents, never touches the undo stack, and never executes any program or other IDE action.

### Building from source

Prerequisites: Rust stable with target `wasm32-wasip2` (`rustup target add wasm32-wasip2`).

```bash
cargo test
cargo build --release --target wasm32-wasip2
mkdir -p dist
cp target/wasm32-wasip2/release/region_fold.wasm dist/plugin.wasm   # PowerShell: Copy-Item target\wasm32-wasip2\release\region_fold.wasm dist\plugin.wasm -Force
```

`Cargo.toml` uses the official `openidea-plugin` SDK at git tag `v0.1.64` (plugin API `1.27.0`, matching OpenIDEA `0.1.64`). For wider compatibility with older OpenIDEA 1.x releases, rebuild against an older released SDK tag.

Optional local development helpers in this repository: `mise.toml` pins Rust and enables [`mr-boxington`](https://github.com/jdx/mr-boxington) (`mise run test`, `mise run build-wasm`).

### Loading for development

Write the project folder path into `links.json` in the OpenIDEA plugins directory (`%APPDATA%\ai.l0ng.openidea\plugins` on Windows, preserving existing entries):

```json
{ "paths": ["/absolute/path/to/openidea-region-fold"] }
```

Open **Settings › Plugins**, select `Region Fold` under **Linked for development**, click **Review Permissions…** and **Allow**. After rebuilding `dist/plugin.wasm`, reload via **Reload from Disk** in the plugin details or the **Reload Plugins** action.

---

## 中文

为 OpenIDEA 提供类似 VS Code **Fold All Regions / Unfold All Regions** 的功能：一键折叠或展开当前编辑器中的全部自定义 Region 注释区域，不影响普通方法、类或 import 的语法折叠。

### 命令与入口

| 命令 | 中文界面标题 | 默认快捷键 |
| --- | --- | --- |
| `fold-all-regions` | `Region: 折叠所有区域` | 无（可在 设置 › 按键映射 中自行绑定） |
| `unfold-all-regions` | `Region: 展开所有区域` | 无 |

- **查找操作**（`Ctrl+Shift+A` / `⌘⇧A`）搜 `Region` 或 `折叠所有`。
- 编辑器右键菜单 **区域 (Region)** 子菜单。
- 主菜单 **工具 (Tools)**。

### 支持的标记

- `//region 名称` … `//endregion`、`#region` … `#endregion`（覆盖 120 种内置语言行注释符）
- 单行块注释内的 `region` / `endregion`，如 `/* region */`、`<!-- region -->`
- `<editor-fold desc="…">` … `</editor-fold>`
- 支持嵌套；忽略未配对标记；`.vue` / `.svelte` / `.astro` 同时支持模板块注释与 `<script>` 内 `//` 注释。折叠后会把落在折叠内部的光标移到对应 Region 起始行行首（避免编辑器因光标被遮挡而自动展开折叠）。

### 权限说明

`editor.read` 用于读取文本与选区定位 Region 并恢复光标；`ide.commands`（高风险）只用于调用 OpenIDEA 自带的 `code.foldSelection` 与 `code.unfold` 两个折叠动作。不修改文件内容，不执行程序或其他 IDE 命令。
