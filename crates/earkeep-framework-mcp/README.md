# earkeep-framework-mcp

An [MCP](https://modelcontextprotocol.io) server with which an agent starts a debug build of an app made with [earkeep-framework](https://github.com/earkeep/framework-rs), sees it and uses it.

```sh
cargo install --git https://github.com/earkeep/framework-rs earkeep-framework-mcp
claude mcp add earkeep-app -- earkeep-framework-mcp
```

For other clients the command is `earkeep-framework-mcp`, over stdio. In this repository `.mcp.json` sets it up. The app needs no change: `App::run` has the other half.

| Tool | |
|---|---|
| `launch` | `cargo run`, and the page once the window is open. Closes the app that ran before. Compile errors come back as text. |
| `snapshot` | The page as a screen reader finds it, with a ref for each element. With `source`, the line of code that made it. |
| `screenshot` | The page or one element, also when other windows cover it. |
| `click`, `hover`, `drag`, `scroll` | With the pointer, by ref or by place. |
| `fill`, `type`, `press` | Text and keys. |
| `wait_for` | A text that comes or goes. |
| `resize`, `theme` | Other sizes, light and dark. |
| `logs`, `close` | |

Actions wait for background work, up to two seconds, and answer with what changed:

```text
Done. Changed on the page:
gone - status "0 so far" [e9]
new  - status "1 so far" [e9]
```

An element that is disabled or lies under another is not clicked, and the answer says why.

## What it can reach

The server listens on this computer only while it starts an app, and gives the app the address and a secret that is good for that one start. The app connects; it opens no port. Release builds have none of this, nor do debug builds that you start yourself.

An agent with this server can run any package of the workspace, and do in the app what you could do in it, with your files.

## What it does not do

- It cannot join an app that already runs.
- System dialogs, such as the one to choose a file, are not part of the page.
- Stories in the gallery have pages of their own, which the snapshot leaves out: use places in a screenshot there.
