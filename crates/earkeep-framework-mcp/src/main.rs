//! An MCP server with which an agent starts an app, sees it and uses it. See the README.

mod app;
mod tools;

use std::{
    io::{BufRead, Write},
    sync::{Arc, Mutex, mpsc::channel},
};

use serde_json::{Value, json};

use crate::app::Running;

/// The version without a handshake, and those with one.
const MODERN: &str = "2026-07-28";
const EARLIER: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Starts a debug build of an app made with earkeep-framework and uses it as a person would. \
    Begin with `launch`, then `snapshot` for the elements and their refs. Actions answer with what changed on the page. \
    `screenshot` shows how it looks. After changing the app's code, `launch` again; edited `css!` styles show by themselves.";

fn main() {
    let running = Arc::new(Mutex::new(Running::default()));
    let (send, calls) = channel::<(Value, Value, bool)>();
    let worker = running.clone();
    // Beside the reading, so that the end of the input is noticed while something is being built.
    std::thread::spawn(move || {
        let mut tools = tools::Tools::new(worker);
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
            Next::Nothing => {}
        }
    }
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
    Nothing,
}

fn respond(message: &Value) -> Next {
    let (id, params) = (&message["id"], &message["params"]);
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
            "supportedVersions": [MODERN], "capabilities": { "tools": {} }, "instructions": INSTRUCTIONS,
            "_meta": { "io.modelcontextprotocol/serverInfo": server },
        })),
        "ping" => json!({}),
        "tools/list" => for_long(json!({ "tools": tools::list() })),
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
    fn a_method_it_does_not_have() {
        assert_eq!(said(json!({ "id": "a", "method": "prompts/list" }))["error"]["code"], -32601);
    }
}
