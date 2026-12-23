//! The apps that have joined, the lines to them, and the one that was started here.

use std::{
    collections::{BTreeSet, VecDeque},
    fs,
    hash::{BuildHasher, RandomState},
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the app wrote and nobody has read yet: the newest of it.
#[derive(Clone, Default)]
pub struct Log(Arc<Mutex<VecDeque<String>>>);
impl Log {
    const MOST: usize = 400;

    fn follow(&self, from: impl Read + Send + 'static) {
        let lines = self.0.clone();
        thread::spawn(move || {
            let mut from = BufReader::new(from);
            let mut line = vec![];
            while from.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
                let mut lines = lock(&lines);
                if lines.len() == Self::MOST {
                    lines.pop_front();
                }
                lines.push_back(String::from_utf8_lossy(&line).trim_end().to_owned());
                line.clear();
            }
        });
    }
    pub fn take(&self) -> String {
        lock(&self.0).drain(..).collect::<Vec<_>>().join("\n")
    }
}

/// What was started here. Shared with the thread that notices the end, which has to stop what is being started too.
#[derive(Default)]
pub struct Running {
    child: Option<Child>,
    ended: bool,
}
impl Running {
    /// For good: nothing starts after this.
    pub fn stop(&mut self) {
        self.ended = true;
        self.close();
    }
    pub fn close(&mut self) {
        if let Some(mut child) = self.child.take() {
            // It may have ended by itself.
            drop(child.kill());
            drop(child.wait());
        }
    }
    pub fn has_exited(&mut self) -> Option<String> {
        self.child.as_mut()?.try_wait().ok()?.map(|status| status.to_string())
    }
}

/// An app that has joined.
#[derive(Clone)]
pub struct App {
    pub pid: u64,
    pub name: String,
    /// Where its gallery keeps the comments, if it is one.
    pub comments: Option<PathBuf>,
    pub since: Instant,
    /// Which `launch` it is from, if it was started here.
    launch: Option<String>,
    line: Arc<Mutex<BufReader<TcpStream>>>,
}
impl App {
    /// The outer error is that of the line, which cannot be used after it.
    pub fn ask(&self, body: &Value) -> Result<Result<Value, String>, io::Error> {
        let mut line = lock(&self.line);
        writeln!(line.get_mut(), "{body}")?;
        let mut answer = String::new();
        if line.read_line(&mut answer)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let answer: Value = serde_json::from_str(&answer)?;
        Ok(match answer["error"].as_str() {
            Some(error) => Err(error.into()),
            None => Ok(answer["ok"].clone()),
        })
    }
    /// Between two questions there is nothing to read but the end.
    fn is_there(&self) -> bool {
        let line = lock(&self.line);
        let stream = line.get_ref();
        let peek = || {
            stream.set_nonblocking(true)?;
            let peeked = stream.peek(&mut [0]);
            stream.set_nonblocking(false)?;
            peeked
        };
        peek().is_err_and(|e| e.kind() == io::ErrorKind::WouldBlock)
    }
}

/// Lets apps join for as long as this server runs.
pub struct Apps {
    /// For apps: where to connect, and what each says to be known by the other.
    note: Value,
    path: Option<PathBuf>,
    joined: Mutex<Vec<App>>,
    /// Where comments are, also those of galleries that have been closed.
    folders: Mutex<BTreeSet<PathBuf>>,
}

impl Apps {
    /// Listens, and leaves a note in the folder. Without one only apps that are started here can join.
    pub fn open(notes: Option<PathBuf>) -> io::Result<Arc<Self>> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let note = json!({
            "address": listener.local_addr()?.to_string(), "app_secret": secret(), "server_secret": secret(),
            "directory": std::env::current_dir()?,
        });
        let path = notes.and_then(|folder| {
            clear(&folder);
            let left = leave(&folder, &note);
            left.inspect_err(|e| eprintln!("running apps will not join: {}: {e}", folder.display())).ok()
        });
        let apps = Arc::new(Self { note, path, joined: Mutex::default(), folders: Mutex::default() });
        let all = apps.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let all = all.clone();
                // Beside the others, as anyone may connect and say nothing.
                thread::spawn(move || {
                    if let Some(app) = welcome(stream, &all.note) {
                        lock(&all.folders).extend(app.comments.clone());
                        let mut joined = lock(&all.joined);
                        // Such as a gallery that has put its new build in its place.
                        joined.retain(|a| a.pid != app.pid);
                        joined.push(app);
                    }
                });
            }
        });
        Ok(apps)
    }
    /// Takes the note away.
    pub fn close(&self) {
        if let Some(path) = &self.path {
            drop(fs::remove_file(path));
        }
    }
    pub fn all(&self) -> Vec<App> {
        let mut joined = lock(&self.joined);
        joined.retain(App::is_there);
        joined.clone()
    }
    pub fn forget(&self, pid: u64) {
        lock(&self.joined).retain(|a| a.pid != pid);
    }
    pub fn folders(&self) -> Vec<PathBuf> {
        lock(&self.folders).iter().cloned().collect()
    }

    /// Starts the command and waits until its window is open.
    pub fn launch(
        &self,
        mut command: Command,
        running: &Mutex<Running>,
        patience: Duration,
    ) -> Result<(App, Log), String> {
        let launch = secret();
        let mut note = self.note.clone();
        note["launch"] = launch.as_str().into();
        command.env("EARKEEP_PILOT", note.to_string());
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

        let log = Log::default();
        {
            let mut running = lock(running);
            running.close();
            if running.ended {
                return Err("the server is ending".into());
            }
            let mut child = command.spawn().map_err(|e| format!("cannot run {:?}: {e}", command.get_program()))?;
            child.stdout.take().into_iter().for_each(|out| log.follow(out));
            child.stderr.take().into_iter().for_each(|out| log.follow(out));
            running.child = Some(child);
        }
        let started = Instant::now();
        loop {
            if let Some(app) = lock(&self.joined).iter().find(|a| a.launch.as_ref() == Some(&launch)) {
                return Ok((app.clone(), log));
            }
            if let Some(status) = lock(running).has_exited() {
                thread::sleep(Duration::from_millis(100));
                return Err(format!("it ended before its window opened ({status}):\n{}", log.take()));
            }
            if started.elapsed() > patience {
                lock(running).close();
                let hint = "Is it an app made with earkeep-framework, and a debug build?";
                return Err(format!("no window after {} s. {hint}\n{}", patience.as_secs(), log.take()));
            }
            thread::sleep(Duration::from_millis(30));
        }
    }
}

fn secret() -> String {
    // Its keys come from the system's source of randomness.
    let random = || RandomState::new().hash_one(0);
    format!("{:016x}{:016x}", random(), random())
}

/// Where the notes are. `earkeep-framework-shell` has the same function in `line.rs`, which says more about them.
pub fn notes() -> Option<PathBuf> {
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

/// Removes the notes of servers that were killed.
fn clear(folder: &Path) {
    for path in fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path()) {
        let note = fs::read_to_string(&path).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
        let address = note.and_then(|note| note["address"].as_str()?.parse::<SocketAddr>().ok());
        let Some(address) = address.filter(|a| a.ip().is_loopback()) else { continue };
        let tried = TcpStream::connect_timeout(&address, Duration::from_millis(500));
        if tried.is_err_and(|e| e.kind() == io::ErrorKind::ConnectionRefused) {
            drop(fs::remove_file(path));
        }
    }
}

fn leave(folder: &Path, note: &Value) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let path = folder.join(format!("{}-{}.json", std::process::id(), &secret()[..8]));
    let new = path.with_extension("new");
    let mut options = fs::File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
        options.mode(0o600);
    }
    writeln!(options.open(&new)?, "{note}")?;
    // An app may look at any time, and never finds half a note.
    fs::rename(&new, &path)?;
    Ok(path)
}

fn welcome(stream: TcpStream, note: &Value) -> Option<App> {
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let mut line = BufReader::new(stream);
    let hear = |line: &mut BufReader<TcpStream>, most| {
        let mut said = String::new();
        line.by_ref().take(most).read_line(&mut said).ok()?;
        serde_json::from_str::<Value>(&said).ok()
    };
    if hear(&mut line, 256)?["secret"] != note["app_secret"] {
        return None;
    }
    writeln!(line.get_mut(), "{}", json!({ "secret": note["server_secret"] })).ok()?;
    let about = hear(&mut line, 65_536)?;
    line.get_ref().set_read_timeout(Some(Duration::from_secs(30))).ok()?;
    let program = Path::new(about["program"].as_str().unwrap_or("app")).file_stem()?.to_string_lossy().into_owned();
    Some(App {
        pid: about["pid"].as_u64()?,
        name: program,
        comments: about["facts"]["comments"].as_str().map(PathBuf::from),
        since: Instant::now(),
        launch: about["launch"].as_str().map(str::to_owned),
        line: Arc::new(Mutex::new(line)),
    })
}
