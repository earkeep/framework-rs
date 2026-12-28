//! Styles that follow the source while the app runs.
//!
//! The n-th `css!` of a file stays the n-th while its text is edited, so that is how one is
//! found again. When a `css!` was added or taken away the program is out of date, and the file
//! is left alone until it is started again. Off in release builds.

use std::{
    collections::HashMap,
    fs,
    ops::Range,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};

use earkeep_framework_style::{AnyToken, Site, live, parse};

pub struct LiveStyles {
    find: fn(&str) -> Option<AnyToken>,
    files: HashMap<&'static str, Watched>,
    last: Instant,
}

struct Watched {
    path: PathBuf,
    changed: Option<SystemTime>,
    /// Where each `css!` was when the program was built.
    sites: Vec<Site>,
    texts: Vec<String>,
}

const INTERVAL: Duration = Duration::from_millis(250);
/// The source is not on the phone.
const CAN: bool = cfg!(debug_assertions) && !cfg!(any(target_os = "android", target_os = "ios"));

impl LiveStyles {
    pub fn new(find: fn(&str) -> Option<AnyToken>) -> Self {
        Self { find, files: HashMap::new(), last: Instant::now() }
    }

    pub fn interval(&self) -> Option<Duration> {
        CAN.then_some(INTERVAL)
    }

    /// Looks for edits. Returns whether a style is another one now.
    pub fn poll(&mut self) -> bool {
        if !CAN || self.last.elapsed() < INTERVAL {
            return false;
        }
        self.last = Instant::now();
        for site in live::sites() {
            self.files.entry(site.file).or_insert_with(|| Watched::new(site.file));
        }
        let find = self.find;
        self.files.values_mut().fold(false, |any, file| file.poll(find) | any)
    }
}

impl Watched {
    fn new(file: &'static str) -> Self {
        // `file!()` starts at the workspace, which is above the crate that `cargo run` is in.
        let here = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from).or_else(|| std::env::current_dir().ok());
        let here = here.unwrap_or_default();
        let path = here.ancestors().map(|up| up.join(file)).find(|p| p.is_file()).unwrap_or_default();
        let source = fs::read_to_string(&path).unwrap_or_default();
        let found = blocks(&source);
        Self {
            changed: fs::metadata(&path).and_then(|m| m.modified()).ok(),
            sites: found.iter().map(|b| Site { file, line: b.line, column: b.column }).collect(),
            texts: found.into_iter().map(|b| b.text).collect(),
            path,
        }
    }

    fn poll(&mut self, find: fn(&str) -> Option<AnyToken>) -> bool {
        let changed = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        if changed.is_none() || changed == self.changed {
            return false;
        }
        self.changed = changed;
        let found = blocks(&fs::read_to_string(&self.path).unwrap_or_default());
        let name = self.path.display();
        if found.len() != self.sites.len() {
            eprintln!("{name}: styles were added or removed; they show after the next build");
            return false;
        }
        let mut any = false;
        for (i, block) in found.into_iter().enumerate() {
            // Styles with `{…}` holes need their values, which only the program has.
            if block.text == self.texts[i] || block.has_holes {
                continue;
            }
            match parse(&block.text, &find) {
                Ok(decls) => {
                    live::replace(self.sites[i], decls);
                    any = true;
                }
                Err(error) => eprintln!("{name}:{}: {error}", block.line),
            }
            self.texts[i] = block.text;
        }
        any
    }
}

struct Block {
    /// Where it is, in characters, from `css!` to its last bracket.
    range: Range<usize>,
    line: u32,
    column: u32,
    text: String,
    has_holes: bool,
}

/// The source without those styles that the running program follows. If only that stays the same, it has to be built again
/// for nothing.
pub fn without_live_styles(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let (mut rest, mut from) = (String::new(), 0);
    for block in blocks(source).into_iter().filter(|b| !b.has_holes) {
        // The `css!` itself stays, so that one more or less is a difference.
        rest.extend(&chars[from..block.range.start + 4]);
        from = block.range.end;
    }
    rest.extend(&chars[from..]);
    rest
}

/// Each `css! { … }` in a source file, without its comments.
fn blocks(source: &str) -> Vec<Block> {
    let chars: Vec<char> = source.chars().collect();
    let mut found = Vec::new();
    let (mut i, mut line, mut column) = (0, 1, 1);
    let starts = |i: usize, what: &str| what.chars().enumerate().all(|(n, c)| chars.get(i + n) == Some(&c));
    // Skips a comment or a string at `i`, and says where it ends.
    let skip = |i: usize| -> usize {
        let to = |end: &str, from: usize| {
            (from..chars.len()).find(|n| starts(*n, end)).map_or(chars.len(), |n| n + end.chars().count())
        };
        if starts(i, "//") {
            return to("\n", i).saturating_sub(1).max(i + 1);
        }
        if starts(i, "/*") {
            return to("*/", i + 2);
        }
        if chars[i] == '"' {
            let mut n = i + 1;
            while n < chars.len() && chars[n] != '"' {
                n += if chars[n] == '\\' { 2 } else { 1 };
            }
            return (n + 1).min(chars.len());
        }
        i
    };
    while i < chars.len() {
        let mut next = skip(i);
        let word_before = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        if next == i && starts(i, "css!") && !word_before {
            let mut n = i + 4;
            while chars.get(n).is_some_and(|c| c.is_whitespace()) {
                n += 1;
            }
            if chars.get(n).is_some_and(|c| "{([".contains(*c)) {
                let (mut depth, mut text) = (1, String::new());
                let (mut statement, mut has_holes) = (String::new(), false);
                // How deep the `@keyframes` is that this is in: each brace right inside it is a block.
                let mut frames = None;
                n += 1;
                while n < chars.len() {
                    let end = skip(n);
                    if end > n {
                        let part: String = chars[n..end].iter().collect();
                        if chars[n] == '"' {
                            // Quoted for Rust's sake only: see `css!`.
                            let inside = part.trim_matches('"');
                            let bare = inside.starts_with(|c: char| c == '#' || c.is_ascii_digit());
                            text.push_str(if bare { inside } else { &part });
                        }
                        n = end;
                        continue;
                    }
                    match chars[n] {
                        '{' => {
                            has_holes |= frames != Some(depth) && !statement.trim_start().starts_with(['&', '@']);
                            depth += 1;
                            if statement.trim_start().starts_with("@keyframes") {
                                frames = Some(depth);
                            }
                            statement.clear();
                        }
                        '(' | '[' => depth += 1,
                        '}' | ')' | ']' => {
                            if frames == Some(depth) {
                                frames = None;
                            }
                            depth -= 1;
                        }
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                    if matches!(chars[n], ';' | '}') {
                        statement.clear();
                    } else if chars[n] != '{' {
                        statement.push(chars[n]);
                    }
                    text.push(chars[n]);
                    n += 1;
                }
                found.push(Block { range: i..(n + 1).min(chars.len()), line, column, text, has_holes });
                next = (n + 1).min(chars.len());
            }
        }
        for c in &chars[i..next.max(i + 1).min(chars.len())] {
            if *c == '\n' {
                (line, column) = (line + 1, 1);
            } else {
                column += 1;
            }
        }
        i = next.max(i + 1);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframes_are_no_holes() {
        let source = "css! { animation: a 1s; @keyframes a { from { top: 0; } 50%, 60% { top: 1px; } } } css! { @keyframes a { to { top: {x}px; } } } css! { @keyframes a { to { top: 0; } } top: {x}px; }";
        assert_eq!(blocks(source).iter().map(|b| b.has_holes).collect::<Vec<_>>(), [false, true, true]);
    }

    #[test]
    fn finds_each_style_where_the_compiler_does() {
        let source = "const A: Style = css! { color: red; /* css! {} */ };\n// css! { no }\n  let b = css! { width: {w}; };\nlet c = css!{ &:hover { font-size: \"1.5em\"; } grid-template-areas: \"a b\" };";
        let found = blocks(source);
        let seen: Vec<_> = found.iter().map(|b| (b.line, b.column, b.text.trim(), b.has_holes)).collect();
        assert_eq!(
            seen,
            [
                (1, 18, "color: red;", false),
                (3, 11, "width: {w};", true),
                (4, 9, "&:hover { font-size: 1.5em; } grid-template-areas: \"a b\"", false),
            ]
        );
    }
}
