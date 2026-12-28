use std::{
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use serde_json::{Map, Value, json};

use crate::{
    app::{App, Apps, Log, Running, lock},
    events,
};

/// What a parameter is: a JSON type, and what to say about it.
type Param = (&'static str, &'static str, &'static str);

const REF: Param =
    ("ref", "string", "An element from the last snapshot, such as `e12`. It is scrolled into the window.");
const X: Param = ("x", "number", "Instead of `ref`: from the left edge of the window, as in a screenshot.");
const Y: Param = ("y", "number", "With `x`: from the top edge.");

/// Every tool that uses an app takes it.
const APP: Param = (
    "app",
    "string",
    "Which one, by its name or number in `apps`. Otherwise the one used last, or the only one there is.",
);

/// For an app with several windows. Each has refs of its own.
const WINDOW: Param = (
    "window",
    "number",
    "Which one, by its number in `snapshot`, if the app has several windows. Otherwise the one used last.",
);

const TOOLS: &[(&str, &str, &[Param], &[&str])] = &[
    (
        "apps",
        "The debug builds of this project that run now, whoever started them, and where the comments of a gallery are. \
        They join within a second or two of their start.",
        &[],
        &[],
    ),
    (
        "launch",
        "Builds an app with cargo and starts it; returns when its window is open, with the page. The one launched \
        before is closed first, so this is also how to see changed code. Compile errors come back as the error. An \
        app that someone else has started needs no launch: see `apps`.",
        &[
            ("package", "string", "`cargo run -p`: the package in the workspace."),
            ("bin", "string", "`cargo run --bin`, if the package has several."),
            ("example", "string", "`cargo run --example`."),
            ("features", "string", "`cargo run --features`."),
            ("args", "strings", "For the app itself."),
            ("directory", "string", "Where to run cargo. Otherwise where this server was started."),
            ("timeout_seconds", "number", "For building and starting together; 600 unless given."),
        ],
        &[],
    ),
    (
        "snapshot",
        "The page as an outline: roles, names, values, states, and a ref for each element to use in the other \
        tools. It is what a screen reader finds, and includes what is scrolled out of sight.",
        &[
            ("source", "boolean", "Also the view and the line of code that made each element."),
            ("bounds", "boolean", "Also where each element is and how large."),
        ],
        &[],
    ),
    (
        "screenshot",
        "A picture of the page, or of one element. One pixel per point, so that places in it can be used \
        as `x` and `y`.",
        &[
            ("ref", "string", "Only this element, with a little around it."),
            ("sharp", "boolean", "Two pixels per point, to check details."),
        ],
        &[],
    ),
    (
        "record",
        "Starts a video of the page, or of one element: then use the app with the other tools, and end with \
        `stop_recording`. The pointer is in it, and glides to where you click. Pauses between what you do are cut. \
        For a story in a gallery, find it, double-click it so that it can be used, and give the ref of its group. \
        Needs ffmpeg.",
        &[
            ("file", "string", "Where to save it: a new `.mp4`. Otherwise in the folder for temporary files."),
            ("ref", "string", "Only this element, with a little around it, also when it moves."),
            ("sharp", "boolean", "Two pixels per point, for a large screen."),
            ("pauses", "boolean", "Keep the time in which nothing moves, which otherwise is cut to a second."),
        ],
        &[],
    ),
    ("stop_recording", "Ends the video, and says where it is and how long.", &[], &[]),
    (
        "click",
        "Clicks with the pointer. Refuses an element that is disabled or covered by another.",
        &[
            REF,
            X,
            Y,
            ("count", "number", "2 for a double click."),
            ("button", "string", "`left`, `right` or `middle`."),
        ],
        &[],
    ),
    ("hover", "Moves the pointer over an element.", &[REF, X, Y], &[]),
    (
        "drag",
        "Presses at one place, moves to another and lets go. Each is `{\"ref\": …}` or `{\"x\": …, \"y\": …}`.",
        &[("from", "object", "Where to press."), ("to", "object", "Where to let go.")],
        &["from", "to"],
    ),
    (
        "scroll",
        "Turns the wheel over an element.",
        &[REF, X, Y, ("dx", "number", "Points to the right."), ("dy", "number", "Points down.")],
        &[],
    ),
    (
        "fill",
        "Replaces what a text field holds.",
        &[("ref", "string", "The field."), ("text", "string", "What it holds afterwards.")],
        &["ref", "text"],
    ),
    (
        "type",
        "Types key by key where the caret is.",
        &[("text", "string", "A new line is Enter."), ("ref", "string", "What to focus first.")],
        &["text"],
    ),
    (
        "press",
        "Presses keys: `Enter`, `ArrowDown`, `Space`, `cmd+shift+z`. Several with spaces between.",
        &[("keys", "string", "`cmd` is Ctrl on Windows and Linux."), ("ref", "string", "What to focus first.")],
        &["keys"],
    ),
    (
        "wait_for",
        "Waits until a text is on the page, or is gone from it.",
        &[
            ("text", "string", "Part of a line of the snapshot."),
            ("gone", "boolean", "Until it is gone."),
            ("timeout_seconds", "number", "5 unless given, at most 120."),
        ],
        &["text"],
    ),
    (
        "resize",
        "Changes the size of the window.",
        &[("width", "number", "In points."), ("height", "number", "In points.")],
        &["width", "height"],
    ),
    (
        "theme",
        "Shows the light or the dark theme, whatever the system has. An app with a switch of its own may not follow.",
        &[("dark", "boolean", "Dark or light.")],
        &["dark"],
    ),
    ("logs", "What the launched app wrote to its output since this was last asked.", &[], &[]),
    ("close", "Closes the launched app. Those that others started are theirs to close.", &[], &[]),
];

/// They are not about one of the running apps.
const ALONE: [&str; 4] = ["apps", "launch", "logs", "close"];

pub fn list() -> Value {
    let tool = |(name, about, params, required): &(&str, &str, &[Param], &[&str])| {
        let one = |(name, kind, about): &Param| {
            let schema = match *kind {
                "strings" => json!({ "type": "array", "items": { "type": "string" }, "description": about }),
                kind => json!({ "type": kind, "description": about }),
            };
            (name.to_string(), schema)
        };
        let app = (!ALONE.contains(name)).then_some([&APP, &WINDOW]).into_iter().flatten();
        let properties: Map<_, _> = params.iter().chain(app).map(one).collect();
        let looks = ["apps", "snapshot", "screenshot", "wait_for", "logs"].contains(name);
        json!({
            "name": name, "description": about, "annotations": { "readOnlyHint": looks, "openWorldHint": false },
            "inputSchema": { "type": "object", "properties": properties, "required": required },
        })
    };
    TOOLS.iter().map(tool).collect()
}

pub struct Tools {
    apps: Arc<Apps>,
    running: Arc<Mutex<Running>>,
    /// The number of the app that was launched, and what it writes.
    launched: Option<(u64, Log)>,
    /// The number of the app that was used last.
    current: Option<u64>,
    /// The number of the launched app while it is being recorded.
    recorded: Option<u64>,
    /// How long to wait for an app that has just started, or that is putting its new build in its place.
    patience: Duration,
}

impl Tools {
    pub fn new(apps: Arc<Apps>, running: Arc<Mutex<Running>>) -> Self {
        Self { apps, running, launched: None, current: None, recorded: None, patience: Duration::from_secs(5) }
    }

    fn is_launched(&self, pid: u64) -> bool {
        self.launched.as_ref().is_some_and(|l| l.0 == pid)
    }

    fn close(&mut self) -> bool {
        let Some((pid, _)) = self.launched.take() else { return false };
        // The app is about to be killed, and its video would lack the end.
        if self.recorded.take() == Some(pid)
            && let Some(app) = self.apps.all().into_iter().find(|a| a.pid == pid)
        {
            drop(app.ask(&json!({ "do": "stop_recording" })));
        }
        self.current.take_if(|c| *c == pid);
        // It ends with its line, also where cargo does not take it along.
        self.apps.forget(pid);
        lock(&self.running).close();
        true
    }

    /// Why the launched app does not answer. It can be used no more.
    fn end(&mut self) -> String {
        let exited = lock(&self.running).has_exited();
        let log = self.launched.as_ref().map(|l| l.1.take()).unwrap_or_default();
        self.close();
        let what = match exited {
            Some(status) => format!("the app has ended ({status})"),
            None => "the app does not answer, and was stopped".into(),
        };
        format!("{what}; `launch` starts it again. It wrote:\n{log}")
    }

    fn describe(&self, all: &[App]) -> String {
        let line = |app: &App| {
            let by = if self.is_launched(app.pid) { "launched here" } else { "started by someone else" };
            let after = app.since.elapsed().as_secs();
            let comments = app
                .comments
                .as_ref()
                .map(|folder| format!("; a gallery, open comments: {} in {}", events::open(folder), folder.display()));
            format!("- {} ({}), {by}, joined {after} s ago{}", app.name, app.pid, comments.unwrap_or_default())
        };
        all.iter().map(line).collect::<Vec<_>>().join("\n")
    }

    /// The app that a tool is for, which may take a moment to join.
    fn choose(&mut self, wanted: Option<&str>) -> Result<App, String> {
        let start = Instant::now();
        loop {
            let all = self.apps.all();
            let is_wanted = |app: &&App| match (wanted, self.current) {
                (Some(wanted), _) => app.name == wanted || app.pid.to_string() == wanted,
                (None, Some(current)) => app.pid == current,
                (None, None) => true,
            };
            let found: Vec<_> = all.iter().filter(is_wanted).collect();
            match found[..] {
                [app] => {
                    self.current = Some(app.pid);
                    return Ok(app.clone());
                }
                [] => {}
                _ => return Err(format!("several apps run; say which with `app`:\n{}", self.describe(&all))),
            }
            if wanted.is_none() && self.current.is_some_and(|c| self.is_launched(c)) {
                std::thread::sleep(Duration::from_millis(200));
                return Err(self.end());
            }
            if start.elapsed() > self.patience {
                let what = match (wanted, self.current.take()) {
                    (Some(wanted), _) => format!("no app `{wanted}` is running"),
                    (None, Some(_)) => "the app has ended".into(),
                    (None, None) => "no app is running".into(),
                };
                return Err(match self.describe(&all) {
                    others if others.is_empty() => format!("{what}: `launch` one, or have someone start a debug build"),
                    others => format!("{what}. These are:\n{others}"),
                });
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn ask(&mut self, app: &App, body: &Value) -> Result<Value, String> {
        if let Ok(answer) = app.ask(body) {
            return answer;
        }
        // A late answer would be taken for that to the next question.
        self.apps.forget(app.pid);
        if self.is_launched(app.pid) {
            std::thread::sleep(Duration::from_millis(200));
            return Err(self.end());
        }
        Err(format!("{} did not answer. If it is putting a new build in its place, ask again", app.name))
    }

    /// `None` if there is no such tool. What goes wrong in one is for the agent to read.
    pub fn call(&mut self, name: &str, input: &Value) -> Option<Value> {
        TOOLS.iter().find(|t| t.0 == name)?;
        Some(match self.run(name, input) {
            Ok(content) => json!({ "content": [content] }),
            Err(error) => json!({ "content": [text(error)], "isError": true }),
        })
    }

    fn run(&mut self, name: &str, input: &Value) -> Result<Value, String> {
        match name {
            "apps" => {
                let start = Instant::now();
                let mut all = self.apps.all();
                while all.is_empty() && start.elapsed() < self.patience {
                    std::thread::sleep(Duration::from_millis(50));
                    all = self.apps.all();
                }
                let none = || "None runs. `launch` one, or have someone start a debug build.".to_owned();
                return Ok(text(if all.is_empty() { none() } else { self.describe(&all) }));
            }
            "launch" => {
                self.close();
                let patience = seconds(input, 600.0, 3600.0);
                let (app, log) = self.apps.launch(cargo(input)?, &self.running, patience)?;
                self.launched = Some((app.pid, log));
                self.current = Some(app.pid);
                let page = self.ask(&app, &json!({ "do": "snapshot" }))?;
                return Ok(text(format!("The window is open.\n{}", page.as_str().unwrap_or_default())));
            }
            "close" => {
                return Ok(text(if self.close() { "Closed." } else { "No app was launched here." }));
            }
            "logs" => {
                let Some((_, log)) = &self.launched else {
                    return Err("no app was launched here. Others write to the terminal they were started in".into());
                };
                let log = log.take();
                return Ok(text(if log.is_empty() { "Nothing new.".into() } else { log }));
            }
            _ => {}
        }
        let mut app = self.choose(input["app"].as_str())?;
        if name == "wait_for" {
            let (wanted, gone) = (input["text"].as_str().ok_or("`text` is missing")?, input["gone"] == true);
            let (start, patience) = (Instant::now(), seconds(input, 5.0, 120.0));
            loop {
                let page = match self.ask(&app, &json!({ "do": "snapshot", "window": input["window"] })) {
                    // A gallery with a new build is what one may well wait for.
                    Err(_) if self.current == Some(app.pid) && start.elapsed() < patience => {
                        app = self.choose(None)?;
                        continue;
                    }
                    page => page?,
                };
                let page = page.as_str().unwrap_or_default();
                let found: Vec<_> = page.lines().filter(|l| l.contains(wanted)).map(str::trim).collect();
                if found.is_empty() == gone {
                    let after = start.elapsed().as_secs_f32();
                    return Ok(text(format!("After {after:.1} s.\n{}", found.join("\n"))));
                }
                if start.elapsed() > patience {
                    let still = if gone { "still there" } else { "not there" };
                    return Err(format!("{wanted:?} is {still} after {} s:\n{page}", patience.as_secs_f32()));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let mut body = if input.is_object() { input.clone() } else { json!({}) };
        body["do"] = name.into();
        if name == "record" {
            // The app may have been started in another folder.
            body["file"] = video(input["file"].as_str(), &app.name)?.to_string_lossy().into();
        }
        let answer = self.ask(&app, &body)?;
        match name {
            "record" if self.is_launched(app.pid) => self.recorded = Some(app.pid),
            "stop_recording" => _ = self.recorded.take_if(|r| *r == app.pid),
            _ => {}
        }
        Ok(match answer["png"].as_str() {
            Some(data) => json!({ "type": "image", "data": data, "mimeType": "image/png" }),
            None => text(answer.as_str().unwrap_or_default()),
        })
    }
}

fn text(text: impl Into<String>) -> Value {
    json!({ "type": "text", "text": text.into() })
}

fn seconds(input: &Value, usual: f64, most: f64) -> Duration {
    Duration::from_secs_f64(input["timeout_seconds"].as_f64().unwrap_or(usual).clamp(0.0, most))
}

fn video(wanted: Option<&str>, app: &str) -> Result<PathBuf, String> {
    let file = match wanted {
        Some(file) => PathBuf::from(file),
        None => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
            std::env::temp_dir().join("earkeep-recordings").join(format!("{app}-{}.mp4", now.as_millis()))
        }
    };
    std::path::absolute(&file).map_err(|e| format!("{}: {e}", file.display()))
}

fn cargo(input: &Value) -> Result<Command, String> {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command.args(["run", "--quiet"]);
    for (key, flag) in
        [("package", "--package"), ("bin", "--bin"), ("example", "--example"), ("features", "--features")]
    {
        if let Some(value) = input[key].as_str() {
            // In one piece, so that a value is never taken for another flag.
            command.arg(format!("{flag}={value}"));
        }
    }
    if let Some(args) = input["args"].as_array() {
        command.arg("--").args(args.iter().filter_map(Value::as_str));
    }
    if let Some(directory) = input["directory"].as_str().map(PathBuf::from) {
        if !directory.is_dir() {
            return Err(format!("{} is not a folder", directory.display()));
        }
        command.current_dir(directory);
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_required_parameter_is_described() {
        for tool in list().as_array().unwrap() {
            let schema = &tool["inputSchema"];
            for name in schema["required"].as_array().unwrap() {
                assert!(schema["properties"].get(name.as_str().unwrap()).is_some(), "{tool}");
            }
        }
    }
    #[test]
    fn what_is_wrong_is_for_the_agent_to_read() {
        let mut tools = Tools::new(Apps::open(None).unwrap(), Default::default());
        tools.patience = Duration::ZERO;
        assert!(tools.call("fly", &Value::Null).is_none());
        let refused = tools.call("click", &json!({ "ref": "e1" })).unwrap();
        assert_eq!(refused["isError"], true);
        assert!(refused["content"][0]["text"].as_str().unwrap().contains("launch"));
    }
    #[test]
    fn cargo_gets_what_was_asked_for() {
        let command = cargo(&json!({ "package": "kits", "bin": "kits", "args": ["--release"] })).unwrap();
        let args: Vec<_> = command.get_args().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(args, ["run", "--quiet", "--package=kits", "--bin=kits", "--", "--release"]);
        assert!(cargo(&json!({ "directory": "/not/there" })).is_err());
    }
}
