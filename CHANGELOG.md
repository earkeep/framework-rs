# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com). Until 1.0, a minor version may break things; the changelog says what and how to adapt.

## 0.1.0, unreleased

The first version.

- Views, ViewModels, a container that the compiler checks, values that update only what read them.
- CSS on elements without the cascade: flexbox, grid, gradients, shadows, transforms, transitions, media queries. Styles follow while the app runs.
- Tokens and themes; tokens can be derived from others and extended.
- Drawing with wgpu; text with parley and swash; SVG.
- Stories, a gallery with comments and a switch between UI kits, tests without a window, checks for contrast, size and names.
- UI kits: `earkeep-apple`, `earkeep-material`, `earkeep-fluent`, and `earkeep-kit` to make others.
- Windows without a title bar: `env(titlebar-…)`, `app-region: drag`, buttons drawn on Windows and Linux.
- `earkeep-mcp`, an MCP server with which an agent starts an app, sees it and uses it.
- Examples: todos, a markdown editor, a disk map, the kits side by side.
