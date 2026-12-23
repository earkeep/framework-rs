//! Comments from the gallery as events, after the MCP extension `io.modelcontextprotocol/events`.
//!
//! A comment is a file. A cursor is the time at which the last one that was told of was written, so it holds over a
//! restart of the gallery and of this server.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};

use crate::app::{Apps, lock};

pub const EXTENSION: &str = "io.modelcontextprotocol/events";
const NAME: &str = "gallery.comment";
const LOOK_EVERY: Duration = Duration::from_millis(300);
/// In characters. The rest is in the file.
const MOST: usize = 20_000;

pub fn list() -> Value {
    json!([{
        "name": NAME,
        "title": "Comment in the gallery",
        "description": "Someone who looks at the app's gallery has left a comment on an element of a story, or has \
            edited one: what should change, in which story, and the file and line of the element. Make the change, \
            then delete the comment's file, which resolves it.",
        "delivery": ["push", "poll"],
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        "payloadSchema": {
            "type": "object",
            "properties": {
                "file": { "type": "string", "description": "The file of the comment. Deleting it resolves the comment." },
                "comment": { "type": "string", "description": "What it says and what it is about, as Markdown." },
            },
            "required": ["file", "comment"],
        },
    }])
}

/// Why a subscription is refused: a code, what to say, and data.
type Refusal = (i32, &'static str, Value);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Start {
    from: u64,
    /// Older ones than were asked for are left out.
    truncated: bool,
}

fn start(params: &Value, now: u64) -> Result<Start, Refusal> {
    if params["name"] != NAME {
        return Err((-32023, "NotFound", json!({ "kind": "event" })));
    }
    let takes = |arguments: &Value| arguments.is_null() || arguments.as_object().is_some_and(|a| a.is_empty());
    if !takes(&params["arguments"]) {
        return Err((-32602, "`gallery.comment` takes no arguments", Value::Null));
    }
    let from = match &params["cursor"] {
        Value::Null => return Ok(Start { from: now, truncated: false }),
        cursor => cursor.as_str().and_then(|c| c.parse().ok()),
    };
    let from: u64 = from.ok_or((-32602, "this cursor is not from here", Value::Null))?;
    let oldest = params["maxAgeMs"].as_u64().map_or(0, |ms| now.saturating_sub(ms.saturating_mul(1_000_000)));
    Ok(Start { from: from.max(oldest), truncated: oldest > from })
}

fn nanos(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64)
}

struct Found {
    at: u64,
    file: PathBuf,
    comment: String,
}
impl Found {
    fn event(self) -> Value {
        let id = self.file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        json!({
            "eventId": format!("{id}-{}", self.at), "name": NAME, "timestamp": date(self.at),
            "data": { "file": self.file, "comment": self.comment }, "cursor": self.at.to_string(),
        })
    }
}

/// The files of open comments.
fn files(folder: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path());
    files.filter(|p| p.extension().is_some_and(|e| e == "md"))
}
pub fn open(folder: &Path) -> usize {
    files(folder).count()
}

/// The comments written after a time, the oldest first.
fn since(folders: &[PathBuf], from: u64) -> Vec<Found> {
    let read = |file: PathBuf| {
        let at = nanos(fs::metadata(&file).and_then(|m| m.modified()).ok()?);
        if at <= from {
            return None;
        }
        let text = fs::read_to_string(&file).ok()?;
        // The rest of the header is for the gallery.
        let comment = text.strip_prefix("<!-- gallery:annotation\n")?.split_once("\n-->")?.1.trim();
        Some(Found { at, file, comment: comment.chars().take(MOST).collect() })
    };
    let mut found: Vec<_> = folders.iter().flat_map(|folder| files(folder)).filter_map(read).collect();
    found.sort_by_key(|f| f.at);
    found
}

/// `2026-12-01T09:30:00.123Z`
fn date(nanos: u64) -> String {
    let (seconds, rest) = (nanos / 1_000_000_000, nanos / 1_000_000_000 % 86_400);
    // Days since March of the year 0, so that a leap day is the last of its year.
    let z = seconds / 86_400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (month, day) = (if mp < 10 { mp + 3 } else { mp - 9 }, doy - (153 * mp + 2) / 5 + 1);
    let year = yoe + era * 400 + u64::from(month <= 2);
    let (h, m, s, ms) = (rest / 3600, rest / 60 % 60, rest % 60, nanos / 1_000_000 % 1000);
    format!("{year:04}-{month:02}-{day:02}T{h:02}:{m:02}:{s:02}.{ms:03}Z")
}

pub struct Events {
    apps: Arc<Apps>,
    /// By the id of the request that opened each.
    streams: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl Events {
    pub fn new(apps: Arc<Apps>) -> Self {
        Self { apps, streams: Mutex::default() }
    }

    pub fn poll(&self, params: &Value) -> Result<Value, Refusal> {
        let start = start(params, nanos(SystemTime::now()))?;
        let mut found = since(&self.apps.folders(), start.from);
        let most = params["maxEvents"].as_u64().map_or(usize::MAX, |n| n.max(1) as usize);
        let more = found.len() > most;
        found.truncate(most);
        let cursor = found.last().map_or(start.from, |f| f.at).to_string();
        let events: Vec<_> = found.into_iter().map(Found::event).collect();
        Ok(json!({
            "events": events, "cursor": cursor, "truncated": start.truncated, "hasMore": more, "nextPollMs": 1000,
        }))
    }

    /// Tells of comments through `say` until `cancel` is called with the same id.
    pub fn stream(&self, id: &Value, params: &Value, say: fn(Value)) -> Result<(), Refusal> {
        let Start { mut from, truncated } = start(params, nanos(SystemTime::now()))?;
        let heartbeat = params["heartbeatMs"].as_u64().unwrap_or(30_000).clamp(5_000, 60_000);
        let is_over = Arc::new(AtomicBool::new(false));
        if let Some(other) = lock(&self.streams).insert(id.to_string(), is_over.clone()) {
            other.store(true, Ordering::Relaxed);
        }
        let (apps, id) = (self.apps.clone(), id.clone());
        let tell = move |what: &str, mut params: Value| {
            params["_meta"] = json!({ "io.modelcontextprotocol/subscriptionId": id });
            say(json!({ "jsonrpc": "2.0", "method": format!("notifications/events/{what}"), "params": params }));
        };
        thread::spawn(move || {
            tell("active", json!({ "cursor": from.to_string(), "truncated": truncated, "heartbeatMs": heartbeat }));
            let mut last = Instant::now();
            while !is_over.load(Ordering::Relaxed) {
                for found in since(&apps.folders(), from) {
                    if is_over.load(Ordering::Relaxed) {
                        return;
                    }
                    from = found.at;
                    tell("event", found.event());
                    last = Instant::now();
                }
                if last.elapsed() + LOOK_EVERY >= Duration::from_millis(heartbeat) {
                    tell("heartbeat", json!({ "cursor": from.to_string() }));
                    last = Instant::now();
                }
                thread::sleep(LOOK_EVERY);
            }
        });
        Ok(())
    }

    pub fn cancel(&self, id: &Value) {
        if let Some(is_over) = lock(&self.streams).remove(&id.to_string()) {
            is_over.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_is_where_to_go_on() {
        let now = 10_000_000_000;
        let asked = |cursor: Value, age: Value| {
            start(&json!({ "name": NAME, "arguments": {}, "cursor": cursor, "maxAgeMs": age }), now)
        };
        assert_eq!(asked(Value::Null, json!(1)), Ok(Start { from: now, truncated: false }));
        assert_eq!(asked(json!("7"), Value::Null), Ok(Start { from: 7, truncated: false }));
        assert_eq!(asked(json!("7"), json!(1000)), Ok(Start { from: 9_000_000_000, truncated: true }));
        assert_eq!(asked(json!("x"), Value::Null).unwrap_err().0, -32602);
        assert_eq!(start(&json!({ "name": "other" }), now).unwrap_err().0, -32023);
        assert_eq!(start(&json!({ "name": NAME, "arguments": { "a": 1 } }), now).unwrap_err().0, -32602);
    }
    #[test]
    fn dates() {
        assert_eq!(date(951_782_400_000_000_000), "2000-02-29T00:00:00.000Z");
        assert_eq!(date(1_798_068_600_123_000_000), "2026-12-23T23:30:00.123Z");
    }
}
