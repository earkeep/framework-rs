//! The app that runs, and the line to it.

use std::{
    collections::VecDeque,
    hash::{BuildHasher, RandomState},
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use serde_json::Value;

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
        std::thread::spawn(move || {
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

/// Shared with the thread that notices the end, which has to stop what is being started too.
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
    fn close(&mut self) {
        if let Some(mut child) = self.child.take() {
            // It may have ended by itself.
            drop(child.kill());
            drop(child.wait());
        }
    }
    fn has_exited(&mut self) -> Option<String> {
        self.child.as_mut()?.try_wait().ok()?.map(|status| status.to_string())
    }
}

pub struct App {
    running: Arc<Mutex<Running>>,
    line: BufReader<TcpStream>,
    pub log: Log,
}

impl App {
    /// Starts the command and waits until its window is open.
    pub fn start(mut command: Command, running: Arc<Mutex<Running>>, patience: Duration) -> Result<Self, String> {
        let fail = |e: std::io::Error| e.to_string();
        let listener = TcpListener::bind("127.0.0.1:0").map_err(fail)?;
        listener.set_nonblocking(true).map_err(fail)?;
        // Its keys come from the system's source of randomness.
        let random = || RandomState::new().hash_one(0);
        let token = format!("{:016x}{:016x}", random(), random());
        command.env("EARKEEP_PILOT", format!("{} {token}", listener.local_addr().map_err(fail)?));
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

        let log = Log::default();
        {
            let mut running = lock(&running);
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
            if let Ok((stream, _)) = listener.accept() {
                if let Some(line) = welcome(stream, &token) {
                    return Ok(Self { running, line, log });
                }
                continue;
            }
            if let Some(status) = lock(&running).has_exited() {
                std::thread::sleep(Duration::from_millis(100));
                return Err(format!("it ended before its window opened ({status}):\n{}", log.take()));
            }
            if started.elapsed() > patience {
                lock(&running).close();
                let hint = "Is it an app made with earkeep-framework, and a debug build?";
                return Err(format!("no window after {} s. {hint}\n{}", patience.as_secs(), log.take()));
            }
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    pub fn ask(&mut self, body: &Value) -> Result<Value, String> {
        let mut answer = String::new();
        let line = &mut self.line;
        let asked = writeln!(line.get_mut(), "{body}").and_then(|()| line.read_line(&mut answer));
        if let Ok(1..) = asked {
            let answer: Value = serde_json::from_str(&answer).map_err(|e| e.to_string())?;
            return match answer["error"].as_str() {
                Some(error) => Err(error.into()),
                None => Ok(answer["ok"].clone()),
            };
        }
        std::thread::sleep(Duration::from_millis(200));
        let exited = lock(&self.running).has_exited();
        // A late answer would be taken for that to the next question.
        lock(&self.running).close();
        let what = match exited {
            Some(status) => format!("the app has ended ({status})"),
            None => "the app does not answer, and was stopped".into(),
        };
        Err(format!("{what}; `launch` starts it again. It wrote:\n{}", self.log.take()))
    }
}

impl Drop for App {
    fn drop(&mut self) {
        lock(&self.running).close();
    }
}

fn welcome(stream: TcpStream, token: &str) -> Option<BufReader<TcpStream>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let mut line = BufReader::new(stream);
    let mut said = String::new();
    line.by_ref().take(64).read_line(&mut said).ok()?;
    if said.trim_end() != token {
        return None;
    }
    line.get_ref().set_read_timeout(Some(Duration::from_secs(30))).ok()?;
    Some(line)
}
