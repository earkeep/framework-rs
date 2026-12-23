//! Lets an agent use the app, through `earkeep-mcp`.
//!
//! Only in debug builds, and only when the app was started by it: the app then connects to the
//! address in `EARKEEP_PILOT`. It opens no port itself. Requests and answers are lines of JSON.

use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpStream},
    sync::mpsc::{Sender, channel},
    time::{Duration, Instant},
};

use earkeep_scene::{Image, Point, Rect};
use earkeep_tree::{Button, KeyPress, Modifiers, NodeId, Semantics, Tree};
use serde_json::{Value, json};
use slotmap::{Key, KeyData};

#[derive(Debug)]
pub struct Request {
    pub body: Value,
    pub reply: Sender<Answer>,
}
pub type Answer = Result<Value, String>;

const ADDRESS: &str = "EARKEEP_PILOT";
/// Longer than between two clicks that count as one double click.
const APART: Duration = Duration::from_millis(450);

pub fn is_wanted() -> bool {
    cfg!(debug_assertions) && std::env::var_os(ADDRESS).is_some()
}

/// Connects, if someone waits for it. `ended` is called when they are gone.
pub fn start(send: impl Fn(Request) -> bool + Send + 'static, ended: impl FnOnce() + Send + 'static) {
    if !is_wanted() {
        return;
    }
    std::thread::spawn(move || {
        if let Err(error) = serve(&send) {
            eprintln!("{ADDRESS}: {error}");
        }
        ended();
    });
}

fn serve(send: &dyn Fn(Request) -> bool) -> std::io::Result<()> {
    let wanted = std::env::var(ADDRESS).unwrap_or_default();
    let (address, token) = wanted.split_once(' ').unwrap_or_default();
    let address = address.parse::<SocketAddr>().map_err(std::io::Error::other)?;
    if !address.ip().is_loopback() {
        return Err(std::io::Error::other("only from this computer"));
    }
    let mut stream = TcpStream::connect(address)?;
    writeln!(stream, "{token}")?;
    let mut last_click = None::<Instant>;
    for line in BufReader::new(stream.try_clone()?).lines() {
        let body: Value = serde_json::from_str(&line?)?;
        let clicks = matches!(body["do"].as_str(), Some("click" | "drag"));
        if let Some(last) = last_click.filter(|_| clicks) {
            std::thread::sleep(APART.saturating_sub(last.elapsed()));
        }
        let (reply, answer) = channel();
        if !send(Request { body, reply }) {
            break;
        }
        let Ok(answer) = answer.recv() else { break };
        if clicks {
            last_click = Some(Instant::now());
        }
        let answer = match answer {
            Ok(value) => json!({ "ok": value }),
            Err(error) => json!({ "error": error }),
        };
        writeln!(stream, "{answer}")?;
    }
    Ok(())
}

/// `e12`, or `e12v3` for the third element in the same place in memory. An element keeps it for
/// as long as it exists, and no other element ever gets it.
fn name(id: NodeId) -> String {
    let id = id.data().as_ffi();
    match (id as u32, id >> 32) {
        (index, 1) => format!("e{index}"),
        (index, version) => format!("e{index}v{version}"),
    }
}
fn find(tree: &Tree, name: &str) -> Result<NodeId, String> {
    let bare = name.trim_start_matches(['@', '[']).trim_end_matches(']');
    let parts = bare.strip_prefix('e').map(|rest| rest.split_once('v').unwrap_or((rest, "1")));
    let number = parts.and_then(|(index, version)| Some((index.parse::<u32>().ok()?, version.parse::<u32>().ok()?)));
    let (index, version) = number.ok_or_else(|| format!("`{name}` is not a ref: they look like `e12`"))?;
    let id = NodeId::from(KeyData::from_ffi((version as u64) << 32 | index as u64));
    let is_same = id.data().as_ffi() == ((version as u64) << 32 | index as u64);
    if is_same && tree.exists(id) {
        Ok(id)
    } else {
        Err(format!("{name} is no longer on the page: take a new snapshot"))
    }
}

/// The page as an indented outline, with a ref for each element.
pub fn outline(tree: &Tree, source: bool, bounds: bool) -> String {
    fn write(tree: &Tree, s: &Semantics, depth: usize, (source, bounds): (bool, bool), out: &mut String) {
        *out += &format!("{}- {}", "  ".repeat(depth), s.role.name());
        if !s.name.is_empty() {
            *out += &format!(" {:?}", s.name);
        }
        if depth > 0 {
            *out += &format!(" [{}]", name(s.id));
        }
        if let Some(value) = &s.value {
            *out += &format!(" = {value:?}");
        }
        if let Some(r) = s.range {
            *out += &format!(" = {} of {} to {}", r.now, r.min, r.max);
        }
        let checked = s.checked.map(|on| if on { "checked" } else { "not checked" });
        let words =
            [checked, s.disabled.then_some("disabled"), s.focused.then_some("focused"), s.modal.then_some("modal")];
        for word in words.into_iter().flatten() {
            *out += &format!(" ({word})");
        }
        if bounds {
            let b = s.bounds;
            *out += &format!(" at {:.0},{:.0} size {:.0}x{:.0}", b.x, b.y, b.w, b.h);
        }
        let origin = tree.origin(s.id);
        if let Some((file, line)) = origin.place.filter(|_| source) {
            *out += &format!(" from {file}:{line} in {}", origin.view);
        }
        *out += "\n";
        s.children.iter().for_each(|c| write(tree, c, depth + 1, (source, bounds), out));
    }
    let mut out = String::new();
    write(tree, &tree.semantics(), 0, (source, bounds), &mut out);
    out
}

/// The lines that went and those that came.
pub fn difference(before: &str, after: &str) -> String {
    const MOST: usize = 40;
    let lines = |text: &str| text.lines().map(|l| l.trim_start().to_owned()).collect::<Vec<_>>();
    let (mut gone, mut new) = (lines(before), vec![]);
    for line in lines(after) {
        match gone.iter().position(|l| *l == line) {
            Some(at) => _ = gone.remove(at),
            None => new.push(line),
        }
    }
    let all: Vec<_> = gone.iter().map(|l| format!("gone {l}")).chain(new.iter().map(|l| format!("new  {l}"))).collect();
    match all.len() {
        0 => "Done. Nothing changed in the outline of the page.".into(),
        n if n > MOST => format!("Done. {n} lines changed: take a snapshot."),
        _ => format!("Done. Changed on the page:\n{}", all.join("\n")),
    }
}

fn number(body: &Value, key: &str) -> Option<f32> {
    body[key].as_f64().map(|n| n as f32)
}
fn text<'a>(body: &'a Value, key: &str) -> Result<&'a str, String> {
    body[key].as_str().ok_or_else(|| format!("`{key}` is missing"))
}

/// Where a request points: at an element, which is scrolled into the window first, or at a place.
fn place(tree: &Tree, body: &Value, turn: &mut dyn FnMut()) -> Result<Point, String> {
    let Some(wanted) = body["ref"].as_str() else {
        let at = number(body, "x").zip(number(body, "y")).ok_or("say where: `ref`, or `x` and `y`")?;
        let (width, height) = tree.size();
        let inside = (0.0..width).contains(&at.0) && (0.0..height).contains(&at.1);
        return if inside { Ok(Point::new(at.0, at.1)) } else { Err(format!("the window is {width}x{height}")) };
    };
    let id = find(tree, wanted)?;
    tree.scroll_into_view(id);
    turn();
    let middle = tree.bounds(id).ok_or_else(|| format!("{wanted} is gone"))?.center();
    let hit = tree.hit_test(middle).ok_or_else(|| format!("{wanted} is outside of the window or takes no clicks"))?;
    let up = |from| std::iter::successors(Some(from), |id| tree.parent(*id));
    // A text is not hit itself, but what it is in.
    if up(hit).any(|h| h == id) || tree.parent(id) == Some(hit) {
        return Ok(middle);
    }
    let mut over = None;
    tree.semantics().walk(&mut |s| {
        if up(hit).any(|h| h == s.id) && s.id != tree.root() {
            over = Some(format!("{} {:?} [{}]", s.role.name(), s.name, name(s.id)));
        }
    });
    Err(format!("{wanted} is covered by {}", over.as_deref().unwrap_or("something else")))
}

/// Does what a user would. `turn` lets the page follow in between.
pub fn act(tree: &Tree, body: &Value, turn: &mut dyn FnMut()) -> Result<(), String> {
    let none = Modifiers::NONE;
    let press = |keys: &str, turn: &mut dyn FnMut()| -> Result<(), String> {
        let press = KeyPress::parse(keys)?;
        tree.key_pressed(press.clone());
        turn();
        tree.key_released(press);
        turn();
        Ok(())
    };
    match text(body, "do")? {
        "click" => {
            let button = match body["button"].as_str().unwrap_or("left") {
                "left" => Button::Left,
                "right" => Button::Right,
                "middle" => Button::Middle,
                other => return Err(format!("no button `{other}`")),
            };
            if let Some(id) = body["ref"].as_str() {
                let (id, mut disabled) = (find(tree, id)?, false);
                tree.semantics().walk(&mut |s| disabled |= s.id == id && s.disabled);
                if disabled {
                    return Err("it is disabled".into());
                }
            }
            let at = place(tree, body, turn)?;
            for _ in 0..body["count"].as_u64().unwrap_or(1).clamp(1, 3) {
                tree.pointer_pressed(at, button, none);
                turn();
                tree.pointer_released(at, button, none);
                turn();
            }
        }
        "hover" => tree.pointer_moved(place(tree, body, turn)?, none),
        "drag" => {
            let from = place(tree, &body["from"], turn)?;
            let to = place(tree, &body["to"], turn)?;
            tree.pointer_pressed(from, Button::Left, none);
            turn();
            for step in 1..=8 {
                let part = step as f32 / 8.0;
                tree.pointer_moved(Point::new(from.x + (to.x - from.x) * part, from.y + (to.y - from.y) * part), none);
                turn();
            }
            tree.pointer_released(to, Button::Left, none);
        }
        "scroll" => {
            let by = Point::new(number(body, "dx").unwrap_or(0.0), number(body, "dy").unwrap_or(0.0));
            tree.wheel(place(tree, body, turn)?, by, none);
        }
        "fill" => {
            let (wanted, id) = (text(body, "ref")?, find(tree, text(body, "ref")?)?);
            let mut refusal = Some(format!("{wanted} is not a text field"));
            tree.semantics().walk(&mut |s| {
                if s.id == id && s.value.is_some() {
                    refusal = s.disabled.then(|| "it is disabled".into());
                }
            });
            if let Some(refusal) = refusal {
                return Err(refusal);
            }
            tree.focus(Some(id));
            tree.enter_text(id, text(body, "text")?);
        }
        "type" | "press" => {
            if let Some(id) = body["ref"].as_str() {
                tree.focus(Some(find(tree, id)?));
                turn();
            }
            if body["do"] == "press" {
                return text(body, "keys")?.split_whitespace().try_for_each(|keys| press(keys, turn));
            }
            for c in text(body, "text")?.chars() {
                let key = match c {
                    '\n' => "Enter".into(),
                    '\t' => "Tab".into(),
                    c => c.to_string(),
                };
                let text = (!c.is_control()).then(|| key.as_str().into());
                let key = KeyPress { key: key.as_str().into(), text, ..KeyPress::default() };
                tree.key_pressed(key.clone());
                turn();
                tree.key_released(key);
            }
        }
        other => return Err(format!("this app does not know `{other}`")),
    }
    Ok(())
}

/// The page, or one element with a little around it. One pixel per point unless `sharp`, so that
/// places in the picture are places in the window.
pub fn picture(tree: &Tree, body: &Value, turn: &mut dyn FnMut()) -> Answer {
    let part = match body["ref"].as_str() {
        Some(wanted) => {
            let id = find(tree, wanted)?;
            tree.scroll_into_view(id);
            turn();
            Some(tree.bounds(id).ok_or("it is gone")?.grow(8.0))
        }
        None => None,
    };
    let mut scene = tree.frame().scene;
    scene.scale = if body["sharp"] == true { 2.0 } else { 1.0 };
    let mut image = earkeep_render::screenshot(&scene).map_err(|e| e.to_string())?;
    if let Some(part) = part {
        image = crop(&image, part, scene.scale)?;
    }
    Ok(json!({ "png": base64(&image.to_png()), "width": image.width(), "height": image.height() }))
}

fn crop(image: &Image, part: Rect, scale: f32) -> Result<Image, String> {
    let clamp = |v: f32, most: u32| (v * scale).round().clamp(0.0, most as f32) as usize;
    let (left, right) = (clamp(part.x, image.width()), clamp(part.right(), image.width()));
    let (top, bottom) = (clamp(part.y, image.height()), clamp(part.bottom(), image.height()));
    if left >= right || top >= bottom {
        return Err("it is outside of the window".into());
    }
    let row = image.width() as usize * 4;
    let rows = image.rgba().chunks(row).skip(top).take(bottom - top);
    let rgba = rows.flat_map(|r| &r[left * 4..right * 4]).copied().collect();
    Image::from_rgba((right - left) as u32, (bottom - top) as u32, rgba).map_err(|e| e.to_string())
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let bits = three.iter().fold(0u32, |n, b| n << 8 | *b as u32) << (8 * (3 - three.len()));
        for i in 0..4 {
            let letter = LETTERS[(bits >> (18 - 6 * i)) as usize & 63] as char;
            out.push(if i <= three.len() { letter } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_is_padded() {
        assert_eq!(
            ["", "f", "fo", "foo", "foob"].map(|s| super::base64(s.as_bytes())),
            ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]
        );
    }
}
