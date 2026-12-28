# earkeep-framework-mcp

An [MCP](https://modelcontextprotocol.io) server with which an agent uses the debug builds of apps made with [earkeep-framework](https://github.com/earkeep/framework-rs), and hears of the comments that people leave in their gallery.

```sh
cargo install --git https://github.com/earkeep/framework-rs earkeep-framework-mcp
claude mcp add earkeep-app -- earkeep-framework-mcp
```

For other clients the command is `earkeep-framework-mcp`, over stdio. In this repository `.mcp.json` sets it up. The app needs no change: `App::run` has the other half.

Nor does it have to be started in a special way. A debug build joins the agents that work on its project by itself, whether you or the agent ran `cargo run`, and whichever was there first. A gallery that puts its new build in its place joins again.

| Tool | |
|---|---|
| `apps` | The debug builds of this project that run, and where the comments of a gallery are. |
| `launch` | `cargo run`, and the page once the window is open. Closes the app that was launched before. Compile errors come back as text. |
| `snapshot` | The page as a screen reader finds it, with a ref for each element. With `source`, the line of code that made it. |
| `screenshot` | The page or one element, also when other windows cover it. |
| `record`, `stop_recording` | A video of the page or one element while the agent uses it. |
| `click`, `hover`, `drag`, `scroll` | With the pointer, by ref or by place. |
| `fill`, `type`, `press` | Text and keys. |
| `wait_for` | A text that comes or goes. |
| `resize`, `theme` | Other sizes, light and dark. |
| `logs`, `close` | Only for the app that was launched. |

If several apps run, `app` says which one a tool is for. Otherwise it is the one used last.

If an app has several windows, `snapshot` starts with their numbers, and `window` says which one a tool is for. Otherwise it is the one used last. Each window has refs of its own.

Actions wait for background work, up to two seconds, and answer with what changed:

```text
Done. Changed on the page:
gone - status "0 so far" [e9]
new  - status "1 so far" [e9]
```

An element that is disabled or lies under another is not clicked, and the answer says why.

## Videos

`record` starts an `.mp4` and `stop_recording` ends it; what the agent does in between is in it, and what you do in the window too. It needs [ffmpeg](https://ffmpeg.org) in the `PATH` of the app.

- With `ref`, only that element is recorded, also when it moves. For a story in the gallery, that is the group with its name, after a double click on it so that it can be used.
- The pointer is drawn, glides to where the agent clicks, and shows when it is pressed.
- While nothing moves for more than a second, such as when the agent thinks, the rest is cut. `pauses` keeps it. A blinking caret does not count as moving; a spinner does.
- `sharp` has two pixels per point.
- The size stays that of the start. A window or element that grows is made smaller to fit.
- Without `file`, videos are in `earkeep-recordings` in the folder for temporary files. A file that exists is not overwritten. After ten minutes a video ends by itself.

There is no sound, and other windows and system dialogs are not in it.

## Comments as events

A [comment in the gallery](https://github.com/earkeep/framework-rs/blob/main/docs/gallery.md#comments) is the event `gallery.comment`, when it is written and when it is edited. It says what should change, in which story, and the file and line of the element. The agent makes the change and deletes the comment's file, and the pin in the gallery goes.

The server has the MCP extension [`io.modelcontextprotocol/events`](https://modelcontextprotocol.io/extensions/events/overview), with `push` and `poll`. In Claude Code, [event subscriptions](https://claude.com/changelog/mcp-event-subscriptions-in-claude-code) are a beta that has to be turned on:

```sh
CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1 claude
```

Then ask it to "subscribe to `gallery.comment`". The beta is for Pro, Max and Ultra plans; elsewhere Claude Code has no tool to subscribe with.

Without events, ask the agent to "watch the comments of the gallery": Claude Code then follows the folder that `apps` names with a monitor, and wakes up on each comment. Or ask it to resolve the comments when you are done.

If the server is slow to start, such as when `cargo run` in `.mcp.json` has to build it or wait for another build, Claude Code takes it for one with an older protocol, which has no events. Connect it again with `/mcp`, or install the server as above.

## What it can reach

The server listens on this computer only, and leaves a note with its address and two secrets in a folder that only you can read (`earkeep-framework/agents` in `~/Library/Application Support`, `~/.cache` or `%LOCALAPPDATA%`). Debug builds look there every second, and join the servers that were started in the same git checkout; without git, in the same outermost package. Each side has to know the other's secret. The app opens no port. Release builds have none of this.

An agent with this server can run any package of the workspace, and do in its running debug builds what you could do in them, with your files. `EARKEEP_PILOT=off cargo run` keeps an app to itself.

## What it does not do

- It does not build an app again that someone else has started, unless that is a gallery, which does so itself. `launch` starts a second one.
- System dialogs, such as the one to choose a file, are not part of the page.
- Stories in the gallery have pages of their own, which the snapshot leaves out: use places in a screenshot there.
