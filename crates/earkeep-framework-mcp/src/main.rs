//! An MCP server with which an agent uses the debug builds of a project, and hears of comments in its gallery. See the
//! README.

mod app;
mod events;
mod tools;

use std::{
    io::{BufRead, Write},
    sync::{Arc, Mutex, mpsc::channel},
};

use serde_json::{Value, json};

use crate::{
    app::{Apps, Running},
    events::Events,
};

/// The version without a handshake, and those with one.
const MODERN: &str = "2026-07-28";
const EARLIER: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Uses debug builds of apps made with earkeep-framework as a person would. \
    Those of this project join by themselves, whoever started them and however: `apps` lists them. If none runs, `launch` one. \
    Then `snapshot` gives the elements and their refs. Actions answer with what changed on the page. \
    `screenshot` shows how it looks, and `record` makes a video of what you do. Edited `css!` styles show by themselves. After other changes, a gallery that was not \
    started with `launch` builds itself again and joins again; for anything else `launch` again. \
    People leave comments on elements in the gallery. If you can subscribe to MCP events, offer to subscribe to \
    `gallery.comment` when someone works on the look of the app with you. Otherwise offer to watch the folder that `apps` names \
    for new and changed `.md` files, if you can do so in the background, or read them there when asked.";

fn main() {
    let running = Arc::new(Mutex::new(Running::default()));
    let apps = match Apps::open(app::notes()) {
        Ok(apps) => apps,
        Err(error) => {
            eprintln!("apps cannot connect: {error}");
            std::process::exit(1);
        }
    };
    let events = Events::new(apps.clone());
    let (send, calls) = channel::<(Value, Value, bool)>();
    let worker = (apps.clone(), running.clone());
    // Beside the reading, so that the end of the input is noticed while something is being built.
    std::thread::spawn(move || {
        let mut tools = tools::Tools::new(worker.0, worker.1);
        for (id, params, is_modern) in calls {
            let name = params["name"].as_str().unwrap_or_default();
            answer(match tools.call(name, &params["arguments"]) {
                Some(result) => reply(id, result, is_modern),
                None => error(id, -32602, &format!("no tool `{name}`"), Value::Null),
            });
        }
    });
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            answer(error(Value::Null, -32700, "this is not JSON", Value::Null));
            continue;
        };
        match respond(&message) {
            Next::Say(response) => answer(response),
            Next::Call { is_modern } => drop(send.send((message["id"].clone(), message["params"].clone(), is_modern))),
            Next::Poll => answer(match events.poll(&message["params"]) {
                Ok(result) => reply(message["id"].clone(), result, true),
                Err((code, why, data)) => error(message["id"].clone(), code, why, data),
            }),
            Next::Stream => {
                if let Err((code, why, data)) = events.stream(&message["id"], &message["params"], answer) {
                    answer(error(message["id"].clone(), code, why, data));
                }
            }
            Next::Cancel => events.cancel(&message["params"]["requestId"]),
            Next::Nothing => {}
        }
    }
    apps.close();
    app::lock(&running).stop();
}

fn answer(message: Value) {
    let mut out = std::io::stdout().lock();
    // Whoever is gone needs no answer.
    drop(writeln!(out, "{message}").and_then(|()| out.flush()));
}

#[derive(Debug, PartialEq)]
enum Next {
    Say(Value),
    Call { is_modern: bool },
    Poll,
    Stream,
    Cancel,
    Nothing,
}

fn respond(message: &Value) -> Next {
    let (id, params) = (&message["id"], &message["params"]);
    if message["method"] == "notifications/cancelled" {
        return Next::Cancel;
    }
    // Notifications want no answer, and answers are not expected.
    let (Some(method), false) = (message["method"].as_str(), id.is_null()) else { return Next::Nothing };
    let version = params["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
    if let Some(version) = version.filter(|v| *v != MODERN) {
        let data = json!({ "supported": [MODERN], "requested": version });
        return Next::Say(error(id.clone(), -32022, "Unsupported protocol version", data));
    }
    let is_modern = version.is_some();
    let server = json!({ "name": "earkeep-framework-mcp", "version": env!("CARGO_PKG_VERSION") });
    let for_long = |mut result: Value| {
        if is_modern {
            result["ttlMs"] = 3_600_000.into();
            result["cacheScope"] = "public".into();
        }
        result
    };
    let result = match method {
        "initialize" => {
            let wanted = params["protocolVersion"].as_str();
            let version = EARLIER.into_iter().find(|v| wanted == Some(v)).unwrap_or(EARLIER[0]);
            json!({
                "protocolVersion": version, "capabilities": { "tools": {} }, "serverInfo": server,
                "instructions": INSTRUCTIONS,
            })
        }
        "server/discover" if is_modern => for_long(json!({
            "supportedVersions": [MODERN], "instructions": INSTRUCTIONS,
            "capabilities": { "tools": {}, "extensions": { events::EXTENSION: {} } },
            "_meta": { "io.modelcontextprotocol/serverInfo": server },
        })),
        "ping" => json!({}),
        "tools/list" => for_long(json!({ "tools": tools::list() })),
        "events/list" if is_modern => json!({ "events": events::list() }),
        "events/poll" if is_modern => return Next::Poll,
        "events/stream" if is_modern => return Next::Stream,
        "tools/call" => return Next::Call { is_modern },
        _ => return Next::Say(error(id.clone(), -32601, &format!("no method `{method}`"), Value::Null)),
    };
    Next::Say(reply(id.clone(), result, is_modern))
}

fn reply(id: Value, mut result: Value, is_modern: bool) -> Value {
    if is_modern {
        result["resultType"] = "complete".into();
    }
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}
fn error(id: Value, code: i32, message: &str, data: Value) -> Value {
    let mut error = json!({ "code": code, "message": message });
    if !data.is_null() {
        error["data"] = data;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(message: Value) -> Value {
        match respond(&message) {
            Next::Say(value) => value,
            other => panic!("{other:?}"),
        }
    }
    fn modern(method: &str, version: &str) -> Value {
        let meta = json!({
            "io.modelcontextprotocol/protocolVersion": version, "io.modelcontextprotocol/clientCapabilities": {},
        });
        json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": { "_meta": meta } })
    }

    #[test]
    fn shakes_hands_with_earlier_clients() {
        let hello = |v: &str| {
            let hello = json!({ "id": 0, "method": "initialize", "params": { "protocolVersion": v } });
            said(hello)["result"]["protocolVersion"].clone()
        };
        assert_eq!(hello("2025-06-18"), "2025-06-18");
        assert_eq!(hello("1999-01-01"), "2025-11-25");
        assert_eq!(respond(&json!({ "method": "notifications/initialized" })), Next::Nothing);
        let list = said(json!({ "id": 1, "method": "tools/list" }));
        assert!(list["result"].get("resultType").is_none());
    }
    #[test]
    fn answers_clients_without_a_handshake() {
        let found = &said(modern("server/discover", MODERN))["result"];
        assert_eq!((&found["resultType"], &found["supportedVersions"]), (&json!("complete"), &json!([MODERN])));
        let refused = said(modern("tools/list", "2099-01-01"));
        assert_eq!(
            (&refused["error"]["code"], &refused["error"]["data"]["supported"]),
            (&json!(-32022), &json!([MODERN]))
        );
        assert_eq!(respond(&modern("tools/call", MODERN)), Next::Call { is_modern: true });
    }
    #[test]
    fn events_are_for_clients_that_know_of_them() {
        let found = said(modern("server/discover", MODERN));
        assert_eq!(found["result"]["capabilities"]["extensions"][events::EXTENSION], json!({}));
        assert_eq!(said(modern("events/list", MODERN))["result"]["events"][0]["name"], "gallery.comment");
        assert_eq!(respond(&modern("events/stream", MODERN)), Next::Stream);
        assert_eq!(said(json!({ "id": 1, "method": "events/list" }))["error"]["code"], -32601);
        assert_eq!(
            respond(&json!({ "method": "notifications/cancelled", "params": { "requestId": 1 } })),
            Next::Cancel
        );
    }
    #[test]
    fn a_method_it_does_not_have() {
        assert_eq!(said(json!({ "id": "a", "method": "prompts/list" }))["error"]["code"], -32601);
    }
}
