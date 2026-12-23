//! The real server, with an app that is only its half of the line.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{Receiver, channel},
    thread,
    time::Duration,
};

use earkeep_framework_shell::line;
use serde_json::{Value, json};

struct Server {
    child: Child,
    input: Option<ChildStdin>,
    said: Receiver<Value>,
}
impl Server {
    fn start(directory: &PathBuf, home: &PathBuf) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_earkeep-framework-mcp"));
        for name in ["HOME", "LOCALAPPDATA", "XDG_CACHE_HOME"] {
            command.env(name, home);
        }
        let command = command.current_dir(directory).stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = command.spawn().unwrap();
        let (send, said) = channel();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        thread::spawn(move || {
            lines.map_while(Result::ok).all(|l| send.send(serde_json::from_str(&l).unwrap()).is_ok())
        });
        Self { input: child.stdin.take(), child, said }
    }
    fn send(&mut self, mut message: Value) {
        message["jsonrpc"] = "2.0".into();
        message["params"]["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28" });
        writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
    }
    fn next(&self) -> Value {
        self.said.recv_timeout(Duration::from_secs(20)).expect("the server says something")
    }
    fn call(&mut self, name: &str, arguments: Value) -> String {
        self.send(json!({ "id": 9, "method": "tools/call", "params": { "name": name, "arguments": arguments } }));
        self.next()["result"]["content"][0]["text"].as_str().unwrap().to_owned()
    }
    fn end(mut self) {
        drop(self.input.take());
        assert!(self.child.wait().unwrap().success());
    }
}

/// Where the server leaves its note, below what it takes for the user's folder.
fn notes(home: &std::path::Path) -> PathBuf {
    let base = if cfg!(target_os = "macos") { home.join("Library/Application Support") } else { home.to_owned() };
    base.join("earkeep-framework").join("agents")
}

#[test]
fn a_running_app_joins_and_its_comments_are_events() {
    let root = std::env::temp_dir().join(format!("earkeep-joins-{}", std::process::id()));
    let (project, other, home) = (root.join("project"), root.join("other"), root.join("home"));
    let comments = project.join(".gallery/annotations");
    for folder in [&comments, &other, &home] {
        fs::create_dir_all(folder).unwrap();
    }
    for folder in [&project, &other] {
        fs::write(folder.join("Cargo.toml"), "").unwrap();
    }

    // The app is there first.
    line::tell("comments", comments.to_string_lossy().into_owned());
    let (folder, places) = (notes(&home), [project.join("Cargo.toml")]);
    thread::spawn(move || {
        line::follow(&folder, &places, |request| {
            let what = request.body["do"].as_str().unwrap_or_default().to_owned();
            request.reply.send(Ok(format!("did {what}").into())).is_ok()
        })
    });
    let mut stranger = Server::start(&other, &home);
    let mut server = Server::start(&project, &home);
    let apps = server.call("apps", json!({}));
    assert!(apps.contains("started by someone else") && apps.contains("open comments: 0"), "{apps}");
    assert_eq!(server.call("snapshot", json!({})), "did snapshot");
    assert_eq!(server.call("click", json!({ "x": 1, "y": 1, "app": std::process::id().to_string() })), "did click");
    assert!(server.call("close", json!({})).contains("No app was launched here"));
    assert!(stranger.call("apps", json!({})).contains("None runs"), "it is of another project");
    stranger.end();

    let write = |name: &str, says: &str| {
        let new = comments.join(format!("{name}.new"));
        fs::write(&new, format!("<!-- gallery:annotation\n{{}}\n-->\n\n{says}\n")).unwrap();
        fs::rename(new, comments.join(format!("{name}.md"))).unwrap();
    };
    write("a", "Before anyone listened.");
    thread::sleep(Duration::from_millis(50));
    let stream = json!({ "name": "gallery.comment", "arguments": {}, "cursor": null });
    server.send(json!({ "id": "s", "method": "events/stream", "params": stream }));
    let active = server.next();
    assert_eq!(active["method"], "notifications/events/active");
    thread::sleep(Duration::from_millis(50));
    write("b", "Larger.");
    let event = server.next();
    assert_eq!(event["method"], "notifications/events/event");
    let event = &event["params"];
    assert_eq!(event["data"]["comment"], "Larger.");
    assert_eq!(event["data"]["file"], json!(comments.join("b.md")));
    assert_eq!(event["_meta"]["io.modelcontextprotocol/subscriptionId"], "s");
    server.send(json!({ "method": "notifications/cancelled", "params": { "requestId": "s" } }));
    thread::sleep(Duration::from_millis(700));
    write("c", "After it was cancelled.");
    thread::sleep(Duration::from_millis(700));

    // The next server goes on where this one was.
    let cursor = event["cursor"].clone();
    server.end();
    assert_eq!(fs::read_dir(notes(&home)).unwrap().count(), 0, "no note is left");
    let mut server = Server::start(&project, &home);
    assert!(server.call("apps", json!({})).contains("open comments: 3"), "nothing was sent after the cancellation");
    let poll = json!({ "name": "gallery.comment", "cursor": cursor });
    server.send(json!({ "id": 2, "method": "events/poll", "params": poll }));
    let polled = &server.next()["result"];
    assert_eq!(polled["events"].as_array().unwrap().len(), 1);
    assert_eq!(polled["events"][0]["data"]["comment"], "After it was cancelled.");
    server.end();
    fs::remove_dir_all(root).unwrap();
}
