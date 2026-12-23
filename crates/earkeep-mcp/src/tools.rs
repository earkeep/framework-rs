use std::{
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use serde_json::{Map, Value, json};

use crate::app::{App, Running};

/// What a parameter is: a JSON type, and what to say about it.
type Param = (&'static str, &'static str, &'static str);

const REF: Param =
    ("ref", "string", "An element from the last snapshot, such as `e12`. It is scrolled into the window.");
const X: Param = ("x", "number", "Instead of `ref`: from the left edge of the window, as in a screenshot.");
const Y: Param = ("y", "number", "With `x`: from the top edge.");

const TOOLS: &[(&str, &str, &[Param], &[&str])] = &[
    (
        "launch",
        "Builds an app with cargo and starts it; returns when its window is open, with the page. One that runs \
        already is closed first, so this is also how to see changed code. Compile errors come back as the error.",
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
    ("logs", "What the app wrote to its output since this was last asked.", &[], &[]),
    ("close", "Closes the app.", &[], &[]),
];

pub fn list() -> Value {
    let tool = |(name, about, params, required): &(&str, &str, &[Param], &[&str])| {
        let one = |(name, kind, about): &Param| {
            let schema = match *kind {
                "strings" => json!({ "type": "array", "items": { "type": "string" }, "description": about }),
                kind => json!({ "type": kind, "description": about }),
            };
            (name.to_string(), schema)
        };
        let properties: Map<_, _> = params.iter().map(one).collect();
        let looks = ["snapshot", "screenshot", "wait_for", "logs"].contains(name);
        json!({
            "name": name, "description": about, "annotations": { "readOnlyHint": looks, "openWorldHint": false },
            "inputSchema": { "type": "object", "properties": properties, "required": required },
        })
    };
    TOOLS.iter().map(tool).collect()
}

pub struct Tools {
    app: Option<App>,
    running: Arc<Mutex<Running>>,
}

impl Tools {
    pub fn new(running: Arc<Mutex<Running>>) -> Self {
        Self { app: None, running }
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
            "launch" => {
                self.app = None;
                let patience = seconds(input, 600.0, 3600.0);
                let app = self.app.insert(App::start(cargo(input)?, self.running.clone(), patience)?);
                let page = app.ask(&json!({ "do": "snapshot" }))?;
                return Ok(text(format!("The window is open.\n{}", page.as_str().unwrap_or_default())));
            }
            "close" => {
                let was = self.app.take().is_some();
                return Ok(text(if was { "Closed." } else { "No app was running." }));
            }
            _ => {}
        }
        let app = self.app.as_mut().ok_or("no app is running: `launch` one first")?;
        if name == "logs" {
            let log = app.log.take();
            return Ok(text(if log.is_empty() { "Nothing new.".into() } else { log }));
        }
        if name == "wait_for" {
            let (wanted, gone) = (input["text"].as_str().ok_or("`text` is missing")?, input["gone"] == true);
            let (start, patience) = (Instant::now(), seconds(input, 5.0, 120.0));
            loop {
                let page = app.ask(&json!({ "do": "snapshot" }))?;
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
        let answer = app.ask(&body)?;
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
        let mut tools = Tools::new(Default::default());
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
