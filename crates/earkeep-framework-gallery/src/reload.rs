//! Builds the gallery again when its source changes, and puts the new one in its place. Until then, and when the source
//! does not compile, the old one goes on.
//!
//! What only changes a style is not built: the running program follows that by itself.
use std::{
    collections::HashMap,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex, PoisonError},
    thread,
    time::{Duration, Instant, SystemTime},
};

use earkeep_framework::{
    prelude::*,
    shell::{line, live::without_live_styles, restart},
};

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Building {
    /// The program is what the source says.
    #[default]
    No,
    Yes,
    /// What the compiler says.
    Failed(String),
    /// The new program, which waits for its turn.
    Ready(PathBuf),
}

/// Follows the source, if it is told to.
#[derive(Default)]
pub struct Reload {
    pub state: Value<Building>,
    from: Option<Arc<Mutex<Building>>>,
}
#[service]
impl Reload {
    /// One that does nothing.
    pub fn new() -> Self {
        Self::default()
    }
}
impl Reload {
    /// Follows the source of this program. Off in release builds, when an agent has started it (who does so again after a change), where a
    /// program cannot take the place of another, and with `GALLERY_RELOAD=off`.
    pub fn of_this_program() -> Self {
        let is_off = std::env::var("GALLERY_RELOAD").is_ok_and(|v| v == "off");
        if !cfg!(debug_assertions) || !restart::CAN || line::is_launched() || is_off {
            return Self::new();
        }
        let list = |program: &PathBuf| program.with_extension("d").is_file();
        let Some(program) = std::env::current_exe().ok().filter(list) else { return Self::new() };
        let state = Arc::new(Mutex::new(Building::No));
        let to = state.clone();
        thread::spawn(move || {
            if let Some(source) = Source::of(program) {
                source.follow(&to);
            }
        });
        Self::told_by(state)
    }
    /// Shows what another thread says of the build.
    pub fn told_by(from: Arc<Mutex<Building>>) -> Self {
        Self { state: Value::default(), from: Some(from) }
    }
    /// Whether there is something to follow.
    pub fn is_on(&self) -> bool {
        self.from.is_some()
    }
    pub fn follow(&self) {
        let Some(from) = &self.from else { return };
        let now = from.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if now != self.state.get() {
            self.state.set(now);
        }
    }
}

const LOOK_EVERY: Duration = Duration::from_millis(250);

/// What a program was built from.
struct Source {
    program: PathBuf,
    /// When the program that runs was built.
    built: Option<SystemTime>,
    package: PathBuf,
    files: HashMap<PathBuf, File>,
}

struct File {
    now: Seen,
    /// The text in the running program. Nothing if it was edited while that was built.
    built: Option<u64>,
    /// The text that was built last, whether it went well or not.
    tried: Option<u64>,
}

#[derive(Clone, Copy, PartialEq)]
struct Seen {
    changed: Option<SystemTime>,
    /// Of the text, without what the running program follows by itself.
    text: u64,
}
impl Seen {
    fn of(path: &Path) -> Self {
        // Read after the time: what is written in between shows up as a change.
        let changed = changed(path);
        let mut hasher = DefaultHasher::new();
        match fs::read(path).map(String::from_utf8) {
            Ok(Ok(text)) if path.extension().is_some_and(|e| e == "rs") => without_live_styles(&text).hash(&mut hasher),
            Ok(Ok(text)) => text.hash(&mut hasher),
            Ok(Err(bytes)) => bytes.as_bytes().hash(&mut hasher),
            Err(_) => {}
        }
        Self { changed, text: hasher.finish() }
    }
}
fn changed(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

impl Source {
    /// Nothing if cargo did not build it, or has not said from what.
    fn of(program: PathBuf) -> Option<Self> {
        let list = fs::read_to_string(program.with_extension("d")).ok()?;
        let name = program.file_stem()?.to_str()?;
        let mut files = files(&list);
        // What build scripts write is not source.
        let target = program.parent()?;
        files.retain(|file| !file.starts_with(target));
        let manifest = |file: &Path| file.ancestors().skip(1).map(|d| d.join("Cargo.toml")).find(|m| m.is_file());
        // The package has to be the right one, as all of a workspace together may want other features of its crates.
        let main = files.iter().find(|f| f.ends_with(format!("src/bin/{name}.rs"))).and_then(|f| manifest(f));
        let package = match std::env::var_os("CARGO_MANIFEST_DIR") {
            Some(package) => PathBuf::from(package),
            None => main?.parent()?.to_owned(),
        };
        let mut manifests: Vec<_> = files.iter().filter_map(|f| manifest(f)).collect();
        manifests.dedup();
        files.extend(manifests);
        let built = changed(&program);
        let files = files.into_iter().map(|file| {
            let now = Seen::of(&file);
            let text = (now.changed <= built).then_some(now.text);
            (file, File { now, built: text, tried: text })
        });
        Some(Self { files: files.collect(), built, package, program })
    }

    /// Reads what was written since the last time. Returns whether there was something.
    fn look(&mut self) -> bool {
        let mut any = false;
        for (path, file) in &mut self.files {
            if changed(path) != file.now.changed {
                file.now = Seen::of(path);
                any = true;
            }
        }
        any
    }
    /// Whether there is something that the running program cannot follow, and that has not been tried.
    fn is_new(&self) -> bool {
        self.files.values().any(|file| Some(file.now.text) != file.tried)
    }
    /// Whether it is what the running program was built from, such as after a mistake was taken back.
    fn is_as_built(&self) -> bool {
        self.files.values().all(|file| Some(file.now.text) == file.built)
    }

    fn follow(mut self, to: &Mutex<Building>) {
        let tell = |state| *to.lock().unwrap_or_else(PoisonError::into_inner) = state;
        loop {
            // Until all is written: a file may be empty for a moment.
            while self.look() {
                thread::sleep(LOOK_EVERY / 2);
            }
            if self.is_new() {
                self.files.values_mut().for_each(|file| file.tried = Some(file.now.text));
                if self.is_as_built() {
                    tell(Building::No);
                    continue;
                }
                tell(Building::Yes);
                let start = Instant::now();
                let state = self.build();
                if self.look() && self.is_new() {
                    continue;
                }
                match &state {
                    Building::Failed(error) => eprintln!("{error}"),
                    Building::Ready(_) => {
                        eprintln!("The gallery was built again in {:.1} s", start.elapsed().as_secs_f32())
                    }
                    Building::No | Building::Yes => {}
                }
                tell(state);
            }
            thread::sleep(LOOK_EVERY);
        }
    }

    fn build(&mut self) -> Building {
        let cargo = std::env::var_os("CARGO").unwrap_or("cargo".into());
        let name = self.program.file_stem().unwrap_or_default();
        let mut command = Command::new(cargo);
        command.args(["build", "--quiet", "--color=never", "--bin"]).arg(name).current_dir(&self.package);
        let run = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn();
        let mut said = String::new();
        let done = run.and_then(|mut run| {
            if let Some(mut errors) = run.stderr.take() {
                errors.read_to_string(&mut said)?;
            }
            run.wait()
        });
        match done {
            Err(error) => Building::Failed(format!("cargo cannot be run: {error}")),
            Ok(done) if !done.success() => Building::Failed(errors(&said)),
            // Such as after a change that was taken back.
            Ok(_) if changed(&self.program) == self.built => Building::No,
            Ok(_) => Building::Ready(self.program.clone()),
        }
    }
}

/// From what cargo writes beside a program: its path, a colon, and those of its source.
fn files(list: &str) -> Vec<PathBuf> {
    let line = list.lines().next().unwrap_or_default();
    let Some((_, line)) = line.split_once(": ") else { return vec![] };
    let (mut files, mut file) = (vec![], String::new());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&' ') => file.extend(chars.next()),
            ' ' => files.push(std::mem::take(&mut file)),
            c => file.push(c),
        }
    }
    files.push(file);
    files.into_iter().filter(|f| !f.is_empty()).map(PathBuf::from).collect()
}

/// Without the warnings before the first error.
fn errors(said: &str) -> String {
    let start = said.lines().position(|line| line.starts_with("error")).unwrap_or(0);
    said.lines().skip(start).collect::<Vec<_>>().join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_cargo_writes() {
        let list = "/w/target/debug/app-gallery: /w/a/src/lib.rs /w/my\\ app/src/b.rs\n";
        assert_eq!(files(list), [Path::new("/w/a/src/lib.rs"), Path::new("/w/my app/src/b.rs")]);
        assert!(files("").is_empty() && files("/w/app:").is_empty());
        let said = "warning: unused\n --> a.rs\n\nerror[E0425]: not found\n --> b.rs\n\nerror: could not compile `x`\n";
        assert_eq!(errors(said), "error[E0425]: not found\n --> b.rs\n\nerror: could not compile `x`");
        assert_eq!(errors("no such command\n"), "no such command");
    }

    #[test]
    fn a_style_is_no_reason_to_build() {
        let folder = std::env::temp_dir().join(format!("gallery-reload-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("view.rs");
        let write = |text: &str, second: u64| {
            fs::write(&file, text).unwrap();
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000 + second);
            fs::File::options().write(true).open(&file).unwrap().set_modified(time).unwrap();
        };
        write("const A: Style = css! { gap: 1px; };", 0);
        let now = Seen::of(&file);
        let files = HashMap::from([(file.clone(), File { now, built: Some(now.text), tried: Some(now.text) })]);
        let mut source = Source { program: "x".into(), built: None, package: "x".into(), files };
        let mut after = |text: &str, second| {
            write(text, second);
            assert!(source.look() && !source.look());
            (source.is_new(), source.is_as_built())
        };
        let found = [
            after("const A: Style = css! { gap: 1px; };", 1),
            after("const A: Style = css! { gap: 2px; };", 2),
            after("const A: Style = css! { gap: {w}px; };", 3),
            after("const A: Style = css! { gap: {h}px; };", 4),
            after("const A: Style = css! { gap: {h}px; }; const B: Style = css! { gap: 1px; };", 5),
            after("const A: Style = css! { gap: 3px; };", 6),
        ];
        fs::remove_dir_all(&folder).unwrap();
        let (same, other) = ((false, true), (true, false));
        assert_eq!(found, [same, same, other, other, other, same]);
    }
}
