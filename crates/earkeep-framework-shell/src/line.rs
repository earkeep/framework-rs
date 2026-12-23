//! The line from a debug build to the agents that work on it, through `earkeep-framework-mcp`.
//!
//! Each such server leaves a note in a folder that only this user can read: where it listens, and the
//! secrets with which the two know each other. An app looks there while it runs, and joins the servers
//! that were started in its own project. So it does not matter who starts the app, or which of the two
//! is first. The app opens no port itself. `EARKEEP_PILOT=off` keeps it to itself.
//!
//! An app that a server starts gets the note in `EARKEEP_PILOT` instead, belongs to that server alone,
//! and ends with it. Requests and answers are lines of JSON.

use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, mpsc::channel},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use crate::pilot::Request;

const NOTE: &str = "EARKEEP_PILOT";
const LOOK_EVERY: Duration = Duration::from_secs(1);
/// Longer than between two clicks that count as one double click.
const APART: Duration = Duration::from_millis(450);

/// Whether an agent has started this app.
pub fn is_launched() -> bool {
    cfg!(debug_assertions) && std::env::var_os(NOTE).is_some_and(|note| note != "off")
}

static FACTS: Mutex<BTreeMap<&str, String>> = Mutex::new(BTreeMap::new());

/// Something that agents are told about this app when it joins them. To be called before the app runs.
pub fn tell(what: &'static str, value: String) {
    lock(&FACTS).insert(what, value);
}

fn lock<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Where requests go. There may be several agents, and the app answers one request at a time.
struct Desk {
    send: Box<dyn Fn(Request) -> bool + Send>,
    last_click: Option<Instant>,
}
impl Desk {
    /// Nothing if the app is ending.
    fn ask(&mut self, body: Value) -> Option<Value> {
        let clicks = matches!(body["do"].as_str(), Some("click" | "drag"));
        if let Some(last) = self.last_click.filter(|_| clicks) {
            thread::sleep(APART.saturating_sub(last.elapsed()));
        }
        let (reply, answer) = channel();
        if !(self.send)(Request { body, reply }) {
            return None;
        }
        let answer = answer.recv().ok()?;
        if clicks {
            self.last_click = Some(Instant::now());
        }
        Some(match answer {
            Ok(value) => json!({ "ok": value }),
            Err(error) => json!({ "error": error }),
        })
    }
}

/// Joins the agents there are and those that come. `ended` is called when the one that started this app is gone.
pub fn start(send: impl Fn(Request) -> bool + Send + 'static, ended: impl FnOnce() + Send + 'static) {
    if !cfg!(debug_assertions) {
        return;
    }
    if is_launched() {
        let desk = Mutex::new(Desk { send: Box::new(send), last_click: None });
        thread::spawn(move || {
            let note = serde_json::from_str(&std::env::var(NOTE).unwrap_or_default()).unwrap_or_default();
            if let Err(error) = join(&note, &desk) {
                eprintln!("{NOTE}: {error}");
            }
            ended();
        });
    } else if let (None, Some(notes)) = (std::env::var_os(NOTE), notes()) {
        thread::spawn(move || follow(&notes, &places(), send));
    }
}

/// Joins every server whose note is in the folder and that was started in the project of one of `places`.
#[doc(hidden)]
pub fn follow(notes: &Path, places: &[PathBuf], send: impl Fn(Request) -> bool + Send + 'static) -> ! {
    let projects: HashSet<_> = places.iter().map(|p| project(p)).collect();
    let desk = Arc::new(Mutex::new(Desk { send: Box::new(send), last_click: None }));
    let joined = Arc::new(Mutex::new(HashSet::new()));
    loop {
        for path in fs::read_dir(notes).into_iter().flatten().flatten().map(|f| f.path()) {
            if path.extension().is_none_or(|e| e != "json") || lock(&joined).contains(&path) {
                continue;
            }
            let note = fs::read_to_string(&path).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
            let is_ours = |note: &Value| {
                note["directory"].as_str().is_some_and(|dir| projects.contains(&project(Path::new(dir))))
            };
            let Some(note) = note.filter(is_ours) else { continue };
            lock(&joined).insert(path.clone());
            let (desk, joined) = (desk.clone(), joined.clone());
            thread::spawn(move || {
                // Whoever is gone has left a note that the next server clears away.
                drop(join(&note, &desk));
                lock(&joined).remove(&path);
            });
        }
        thread::sleep(LOOK_EVERY);
    }
}

fn join(note: &Value, desk: &Mutex<Desk>) -> io::Result<()> {
    let text = |key: &str| note[key].as_str().unwrap_or_default();
    let address = text("address").parse::<SocketAddr>().map_err(io::Error::other)?;
    if !address.ip().is_loopback() {
        return Err(io::Error::other("only from this computer"));
    }
    let mut stream = TcpStream::connect(address)?;
    // Another program may have the port of a server that is gone. It cannot know the answer.
    writeln!(stream, "{}", json!({ "secret": text("app_secret") }))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut lines = BufReader::new(stream.try_clone()?);
    let mut said = String::new();
    lines.by_ref().take(1024).read_line(&mut said)?;
    let said: Value = serde_json::from_str(&said)?;
    if text("server_secret").is_empty() || said["secret"] != note["server_secret"] {
        return Err(io::Error::other("not the server that left the note"));
    }
    stream.set_read_timeout(None)?;
    let about = json!({
        "pid": std::process::id(), "program": std::env::current_exe().ok(), "launch": note["launch"],
        "facts": *lock(&FACTS),
    });
    writeln!(stream, "{about}")?;
    for line in lines.lines() {
        let body = serde_json::from_str(&line?)?;
        let Some(answer) = lock(desk).ask(body) else { break };
        writeln!(stream, "{answer}")?;
    }
    Ok(())
}

/// Where the notes are. `earkeep-framework-mcp` has the same function: it does without this crate.
fn notes() -> Option<PathBuf> {
    let variable = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        variable("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        std::env::home_dir().map(|home| home.join("Library/Application Support"))
    } else {
        variable("XDG_CACHE_HOME").or_else(|| std::env::home_dir().map(|home| home.join(".cache")))
    };
    Some(base?.join("earkeep-framework").join("agents"))
}

/// What says which project this app is from: its package if cargo runs it, or where it is and was started.
fn places() -> Vec<PathBuf> {
    match std::env::var_os("CARGO_MANIFEST_DIR") {
        Some(package) => vec![package.into()],
        None => [std::env::current_exe(), std::env::current_dir()].into_iter().flatten().collect(),
    }
}

/// The checkout that a file or folder is in, so that worktrees are kept apart; without git the outermost package.
fn project(of: &Path) -> PathBuf {
    let of = fs::canonicalize(of).unwrap_or_else(|_| of.to_owned());
    let checkout = of.ancestors().find(|dir| dir.join(".git").exists());
    let package = || of.ancestors().filter(|dir| dir.join("Cargo.toml").is_file()).last();
    checkout.or_else(package).unwrap_or(&of).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worktree_is_a_project_of_its_own() {
        let root = std::env::temp_dir().join(format!("earkeep-project-{}", std::process::id()));
        let make = |dir: &str, file: &str| {
            fs::create_dir_all(root.join(dir)).unwrap();
            fs::write(root.join(dir).join(file), "").unwrap();
        };
        make("app", ".git");
        make("app/crates/view", "Cargo.toml");
        make("app/worktrees/other", ".git");
        make("app/worktrees/other/crates/view", "Cargo.toml");
        make("bare", "Cargo.toml");
        make("bare/crates/view", "Cargo.toml");
        let of = |dir: &str| project(&root.join(dir));
        let found = [
            of("app/crates/view") == of("app"),
            of("app/worktrees/other/crates/view") == of("app/worktrees/other"),
            of("app/worktrees/other") == of("app"),
            of("bare/crates/view/Cargo.toml") == of("bare"),
        ];
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, [true, true, false, true]);
    }
}
