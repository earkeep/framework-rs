//! The code of a story, taken out of its source file, so that what is shown is what was run.

use earkeep_framework::stories::Entry;

macro_rules! sources {
    ($($file:literal),+ $(,)?) => { &[$(($file, include_str!($file))),+] };
}
const SOURCES: &[(&str, &str)] = sources![
    "catalog.rs",
    "page.rs",
    "apple/content.rs",
    "apple/input.rs",
    "apple/layout.rs",
    "apple/liquid.rs",
    "apple/menus.rs",
    "apple/navigation.rs",
    "apple/presentation.rs",
    "apple/status.rs",
    "material/actions.rs",
    "material/communication.rs",
    "material/containment.rs",
    "material/navigation.rs",
    "material/selection.rs",
    "material/text_inputs.rs",
    "windows/collections.rs",
    "windows/input.rs",
    "windows/menus.rs",
    "windows/navigation.rs",
    "windows/pickers.rs",
    "windows/status.rs",
    "shadcn/actions.rs",
    "shadcn/display.rs",
    "shadcn/input.rs",
    "shadcn/navigation.rs",
    "shadcn/overlay.rs",
];

/// What a story shows, as someone would write it in an app.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Example {
    /// Its doc comment.
    pub note: String,
    pub code: String,
    /// Functions of the same file that the code calls.
    pub helpers: String,
    /// What to import from the kit.
    pub names: Vec<String>,
}

pub fn example(entry: &Entry) -> Example {
    // The path is of the machine that built it, with its own slashes.
    let file = entry.file.replace('\\', "/");
    let of =
        |file: &str| SOURCES.iter().find(|(name, _)| file.ends_with(&format!("/{name}"))).map_or("", |(_, text)| text);
    // `page!` is called from there.
    if file.ends_with("/lib.rs") { section(of("/page.rs"), entry.name) } else { read(of(&file), entry.name) }
}

/// The view of a section of the page, whose story says only its name.
fn section(source: &str, name: &str) -> Example {
    let mut example = read(source, name);
    let view = example.code.trim_matches(|c: char| !is_word(c)).to_owned();
    let made = source.find(&format!("impl View for {view} {{")).and_then(|at| {
        let from = at + source[at..].find("template! {")?;
        inside(source, from + 10)
    });
    // What the macro fills in for each kit.
    let code = dedent(made.unwrap_or_default());
    example.code =
        code.replace("crate::$extras", "Extras").replace("concat!(\"Only in \", $title)", "\"Only in this kit\"");
    example.names = names(&example.code);
    example.names.retain(|name| name != "Extras");
    example
}

/// The place after what closes the bracket at `open`. Strings may have brackets of their own.
fn closing(text: &str, open: usize) -> Option<usize> {
    let (mut depth, mut in_string, mut is_escaped) = (0usize, false, false);
    for (i, c) in text[open..].char_indices() {
        match c {
            _ if is_escaped => is_escaped = false,
            '\\' if in_string => is_escaped = true,
            '"' => in_string = !in_string,
            _ if in_string => {}
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i + c.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

/// What is between the brackets at `open`.
fn inside(text: &str, open: usize) -> Option<&str> {
    Some(&text[open + 1..closing(text, open)? - 1])
}

/// Without the indentation that all lines but the first have in common.
fn dedent(text: &str) -> String {
    let text = text.trim_matches('\n').trim_end();
    let margin = |line: &str| line.len() - line.trim_start().len();
    let least = text.lines().filter(|l| !l.trim().is_empty()).map(margin).min().unwrap_or(0);
    text.lines().map(|l| l.get(least..).unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// The layout around the components of a story says nothing about them.
fn unwrapped(code: &str) -> Option<String> {
    let trimmed = code.trim();
    let rest = trimmed.strip_prefix("<box style={")?;
    let (name, rest) = rest.split_once("}>")?;
    let name = name.trim_start_matches("super::");
    if !["ROW", "TOP", "LINE", "COLUMN", "PANEL"].contains(&name) {
        return None;
    }
    let inner = rest.strip_suffix("</box>")?;
    // Two boxes side by side also begin and end like this.
    let mut depth = 0i32;
    for (i, _) in inner.match_indices('<') {
        if inner[i..].starts_with("</box>") {
            depth -= 1;
        } else if inner[i..].starts_with("<box") {
            let end = inner[i..].find("/>").unwrap_or(usize::MAX);
            let is_closed = inner[i..].find("}>").is_none_or(|open| end < open);
            depth += i32::from(!is_closed);
        }
        if depth < 0 {
            return None;
        }
    }
    Some(dedent(inner))
}

/// The view of a closure's body, or all of the body if there is more to it.
fn body(mut text: &str) -> String {
    loop {
        text = text.trim_start();
        if text.starts_with('{') {
            let Some(block) = inside(text, 0) else { break };
            let is_alone = ["template! {", "super::stage("].iter().any(|s| block.trim_start().starts_with(s));
            if !is_alone {
                return dedent(block);
            }
            text = block;
        } else if text.starts_with("super::stage(") {
            // Something colourful behind it.
            let Some(at) = text.find("template! {") else { break };
            text = &text[at..];
        } else if text.starts_with("template! {") {
            let Some(view) = inside(text, 10) else { break };
            let view = dedent(view);
            return unwrapped(&view).unwrap_or(view).trim().to_owned();
        } else {
            break;
        }
    }
    dedent(text.trim_end().trim_end_matches(','))
}

/// Without the shorthands of the stories for a list of strings.
fn plain_lists(code: &str) -> String {
    let mut out = code.to_owned();
    for short in ["texts([", "three(["] {
        while let Some(at) = out.find(short) {
            let open = at + short.len() - 2;
            let Some(end) = closing(&out, open) else { break };
            let list = format!("{}.map(str::to_owned).to_vec()", &out[open + 1..end - 1]);
            out.replace_range(at..end, &list);
        }
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
/// The words of some code, without those in strings.
fn words(code: &str) -> Vec<&str> {
    code.split('"').step_by(2).flat_map(|part| part.split(|c: char| !is_word(c))).filter(|w| !w.is_empty()).collect()
}

/// Functions at the start of a line, but for stories and what only makes lists of strings.
fn helpers(source: &str, code: &str) -> String {
    let words = words(code);
    let mut found = Vec::new();
    for (at, _) in source.match_indices("\nfn ") {
        let rest = &source[at + 1..];
        let name = rest[3..].split(|c| !is_word(c)).next().unwrap_or_default();
        let is_story = source[..at].ends_with("#[story]");
        if is_story || !words.contains(&name) {
            continue;
        }
        if let Some(end) = rest.find('{').and_then(|open| closing(rest, open)) {
            found.push(&rest[..end]);
        }
    }
    found.join("\n")
}

/// Names of the framework, which its prelude brings.
const PRELUDE: [&str; 14] = [
    "Callback",
    "Value",
    "Children",
    "Style",
    "Some",
    "None",
    "Template",
    "Vec",
    "String",
    "Duration",
    "Rc",
    "ElementRef",
    "Color",
    "Story",
];
/// Components, and types that something is taken from.
fn names(code: &str) -> Vec<String> {
    let parts: Vec<_> = code.split('"').step_by(2).collect();
    let mut all: Vec<String> = Vec::new();
    for part in parts {
        let mut from = 0;
        while let Some(i) = part[from..].find(|c: char| c.is_ascii_uppercase()) {
            let at = from + i;
            let name: String = part[at..].chars().take_while(|c| is_word(*c)).collect();
            from = at + name.len();
            let before = part[..at].chars().next_back();
            let is_type = part[from..].starts_with("::") && !before.is_some_and(|c| is_word(c) || c == ':');
            if (before == Some('<') || is_type) && !PRELUDE.contains(&name.as_str()) && !all.contains(&name) {
                all.push(name);
            }
        }
    }
    all.sort();
    all
}

/// What the story whose function is at `at` shows.
fn story(source: &str, at: usize) -> String {
    let block = source[at..].find('{').and_then(|open| inside(&source[at..], open)).unwrap_or_default();
    let call = block.trim();
    let Some(bars) = call.find("||") else {
        // One function makes several, such as one for each kind of a chart.
        let Some((made_by, given)) = call.strip_suffix(')').and_then(|call| call.split_once('(')) else {
            return call.to_owned();
        };
        let Some(maker) = source.find(&format!("fn {made_by}(")) else { return call.to_owned() };
        let takes = source[maker..].find('(').and_then(|open| inside(&source[maker..], open)).unwrap_or_default();
        let names = takes.split(',').filter_map(|p| p.split_once(':')).map(|(name, _)| name.trim());
        let given: Vec<_> =
            names.zip(given.split(',')).map(|(n, value)| format!("let {n} = {};\n", value.trim())).collect();
        return format!("{}{}", given.concat(), story(source, maker));
    };
    let whole = call[bars + 2..].trim_start();
    let end = if whole.starts_with("template! {") {
        closing(whole, 10)
    } else {
        whole.find(['{', '(']).and_then(|open| closing(whole, open))
    };
    body(&whole[..end.unwrap_or(whole.len())])
}

fn read(source: &str, name: &str) -> Example {
    let Some(at) = source.find(&format!("fn {name}() -> Story")) else { return Example::default() };
    let note: Vec<_> = source[..at]
        .lines()
        .rev()
        .skip_while(|l| l.trim().is_empty() || l.trim().starts_with("#["))
        .map_while(|l| l.trim().strip_prefix("///"))
        .map(str::trim)
        .collect();
    let note = note.into_iter().rev().collect::<Vec<_>>().join(" ");
    let code = story(source, at);
    let helpers = plain_lists(&helpers(source, &code));
    let code = plain_lists(&code);
    let names = names(&format!("{code}\n{helpers}"));
    Example { note, code, helpers, names }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{docs, settings::KITS};

    const SOURCE: &str = r#"
fn places() -> Vec<Place> {
    vec![Place::new("In {", icons::form())]
}

/// Press it.
/// Then again.
#[story]
fn one() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary}>"Save }"</Button>
                    <Rail places={places()} bind={Value::new(0)} names={texts(["a", "b"])} />
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn two() -> Story<Framed> {
    small(|| template! { <Card><text>"Two"</text></Card> }, 90.0)
}
#[story]
fn three() -> Story<Framed> {
    small(
        || {
            let open = Value::new(true);
            template! { <Sheet open={open.clone()} /> }
        },
        90.0,
    )
}
"#;

    #[test]
    fn the_code_is_what_one_would_write() {
        let one = read(SOURCE, "one");
        assert_eq!(one.note, "Press it. Then again.");
        assert_eq!(
            one.code,
            "<Button kind={Kind::Primary}>\"Save }\"</Button>\n<Rail places={places()} bind={Value::new(0)} \
             names={[\"a\", \"b\"].map(str::to_owned).to_vec()} />"
        );
        assert!(one.helpers.starts_with("fn places()") && one.helpers.ends_with('}'), "{}", one.helpers);
        assert_eq!(one.names, ["Button", "Kind", "Place", "Rail"]);
        assert_eq!(read(SOURCE, "two").code, "<Card><text>\"Two\"</text></Card>");
        assert_eq!(read(SOURCE, "two").note, "");
        assert_eq!(
            read(SOURCE, "three").code,
            "let open = Value::new(true);\ntemplate! { <Sheet open={open.clone()} /> }"
        );
    }

    #[test]
    fn every_story_has_code() {
        for (kit, name) in KITS.iter().enumerate() {
            for page in docs::pages(kit) {
                for story in &page.stories {
                    let example = example(story);
                    let code = &example.code;
                    assert!(
                        !code.is_empty() && !format!("{code}{}", example.helpers).contains("Story<"),
                        "{name}: {}: {code}",
                        story.name
                    );
                    let count = |c: char| code.split('"').step_by(2).flat_map(str::chars).filter(|o| *o == c).count();
                    assert_eq!(count('{'), count('}'), "{name}: {}: {code}", story.name);
                    // It is about something of the kit.
                    assert!(!example.names.is_empty() || !example.helpers.is_empty(), "{name}: {}: {code}", story.name);
                }
            }
        }
    }
}
