//! A video of the window, for an agent. The window hands over each frame that it draws, and a thread draws it again
//! into pictures of one size and gives them to ffmpeg. So the app is not held up, and it does not matter whether other
//! windows cover it.
//!
//! An agent is faster than an eye in what it does and slower in between. The video evens that out: the pointer glides
//! to where it is needed, a press can be seen, and what stands still for long is cut.

use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{Receiver, Sender, channel},
    thread::{self, JoinHandle},
    time::Duration,
};

use earkeep_framework_scene::{Affine, Clip, Fill, Point, Prim, Rect, Scene, Shape};
use earkeep_framework_style::Color;

use crate::pilot::Answer;

/// Frames in a second.
const RATE: u32 = 60;
/// How long the picture may stand still before the rest is cut.
const PAUSE: Duration = Duration::from_secs(1);
/// A change up to this size, in points, is a blinking caret and not worth waiting for.
const CARET: (f32, f32) = (4.0, 48.0);
/// How long each step of an agent is seen at least, and a press.
const STEP: Duration = Duration::from_millis(40);
const PRESS: Duration = Duration::from_millis(120);
/// Nobody wants a longer one: it was forgotten.
const LONGEST: Duration = Duration::from_secs(600);

/// A frame of the window.
pub struct Shot {
    /// On the clock of the window.
    pub at: Duration,
    pub scene: Scene,
    /// What of it is in the video.
    pub part: Rect,
    /// Where the pointer is, and whether a button is down.
    pub pointer: Option<(Point, bool)>,
    /// It is in the middle of something that an agent does.
    pub is_led: bool,
}

enum Say {
    Shot(Box<Shot>),
    End { at: Duration, reply: Option<Sender<Answer>> },
}

pub struct Recorder {
    say: Sender<Say>,
    thread: JoinHandle<()>,
    pub path: PathBuf,
}

impl Recorder {
    /// `part` says how large the video is, with so many pixels per point.
    pub fn start(path: &Path, part: Rect, scale: f32, keeps_pauses: bool) -> Result<Self, String> {
        if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("mp4")) {
            return Err("the file has to end in .mp4".into());
        }
        if path.exists() {
            return Err(format!("{} is there already", path.display()));
        }
        if part.is_empty() {
            return Err("it is outside of the window".into());
        }
        // The colours of most videos are stored for four pixels together.
        let side = |v: f32| ((v * scale).ceil() as u32).next_multiple_of(2);
        let size = (side(part.w), side(part.h));
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        let (child, input) = encoder(path, size)?;
        let paint = move |shot: &Shot, pointer| paint(shot, pointer, size, scale);
        let film = Film::new(input, paint, size, scale, keeps_pauses);
        let (say, said) = channel();
        let file = path.to_owned();
        let thread = thread::spawn(move || follow(&said, film, child, &file));
        Ok(Self { say, thread, path: path.to_owned() })
    }
    pub fn take(&self, shot: Shot) {
        // If the thread has ended, the end says why.
        drop(self.say.send(Say::Shot(Box::new(shot))));
    }
    /// The thread answers once the file is complete.
    pub fn end(self, at: Duration, reply: Sender<Answer>) {
        if let Err(unsaid) = self.say.send(Say::End { at, reply: Some(reply) })
            && let Say::End { reply: Some(reply), .. } = unsaid.0
        {
            drop(reply.send(Err("the recording has failed".into())));
        }
    }
    /// For an app that closes: returns once the file is complete.
    pub fn finish(self, at: Duration) {
        drop(self.say.send(Say::End { at, reply: None }));
        drop(self.thread.join());
    }
}

fn follow<P>(said: &Receiver<Say>, film: Film<ChildStdin, P>, mut child: Child, path: &Path)
where
    P: FnMut(&Shot, Option<(Point, bool)>) -> Result<Vec<u8>, String>,
{
    let mut film = Some(film);
    let mut wrong = None;
    let (mut length, mut cut) = (Duration::ZERO, Duration::ZERO);
    // Until the end is said, also if there is nothing more to write.
    let reply = loop {
        let Ok(said) = said.recv() else { break None };
        if let Some(open) = &mut film {
            let (done, end) = match said {
                Say::Shot(shot) => (open.take(*shot), None),
                Say::End { at, reply } => (open.go_on(at), Some(reply)),
            };
            (length, cut) = (open.length(), open.cut);
            if done.is_err() || length >= LONGEST {
                wrong = done.err();
                // Closes the input of ffmpeg, which completes the file.
                film = None;
            }
            if let Some(reply) = end {
                break reply;
            }
        } else if let Say::End { reply, .. } = said {
            break reply;
        }
    };
    drop(film);
    let mut complaint = String::new();
    if let Some(mut errors) = child.stderr.take() {
        drop(errors.read_to_string(&mut complaint));
    }
    match child.wait() {
        Ok(status) if status.success() => {}
        Ok(status) => wrong = Some(format!("ffmpeg has failed ({status}): {}", complaint.trim())),
        Err(error) => wrong = Some(error.to_string()),
    }
    let answer = match wrong {
        Some(wrong) => Err(format!("the recording has failed: {wrong}")),
        None => {
            let mut said = format!("{}\n{:.1} s", path.display(), length.as_secs_f32());
            if cut >= Duration::from_millis(100) {
                said += &format!(", without {:.1} s in which nothing moved", cut.as_secs_f32());
            }
            if length >= LONGEST {
                said += ". It ended by itself, as it was too long";
            }
            Ok(said.into())
        }
    };
    match reply {
        Some(reply) => drop(reply.send(answer)),
        None => _ = answer.inspect_err(|error| eprintln!("{error}")),
    }
}

/// Puts frames that came at any time onto the even beat of a video.
struct Film<W, P> {
    out: W,
    paint: P,
    size: (u32, u32),
    scale: f32,
    keeps_pauses: bool,
    /// What is seen since `time` in the video, which was `last` in the window.
    now: Option<(Shot, Vec<u8>)>,
    time: Duration,
    last: Duration,
    /// When something moved, in the window.
    moved: Duration,
    /// How long the frame that is seen has to be.
    least: Duration,
    written: u64,
    cut: Duration,
}

impl<W: Write, P> Film<W, P>
where
    P: FnMut(&Shot, Option<(Point, bool)>) -> Result<Vec<u8>, String>,
{
    fn new(out: W, paint: P, size: (u32, u32), scale: f32, keeps_pauses: bool) -> Self {
        let zero = Duration::ZERO;
        Self {
            out,
            paint,
            size,
            scale,
            keeps_pauses,
            now: None,
            time: zero,
            last: zero,
            moved: zero,
            least: zero,
            written: 0,
            cut: zero,
        }
    }
    fn length(&self) -> Duration {
        Duration::from_secs_f64(self.written as f64 / RATE as f64)
    }

    /// Shows what is there until the video is as long as `time` says.
    fn write(&mut self) -> Result<(), String> {
        let Some((_, picture)) = &self.now else { return Ok(()) };
        let until = (self.time.min(LONGEST).as_secs_f64() * RATE as f64).round() as u64;
        while self.written < until {
            self.out.write_all(picture).map_err(|e| e.to_string())?;
            self.written += 1;
        }
        Ok(())
    }

    /// Shows what is there until this time in the window.
    fn go_on(&mut self, at: Duration) -> Result<(), String> {
        let passed = at.saturating_sub(self.last);
        let mut seen = passed;
        if !self.keeps_pauses {
            let end = self.moved + PAUSE;
            seen = at.min(end).saturating_sub(self.last.min(end));
            self.cut += passed - seen;
        }
        self.time += seen.max(self.least);
        self.least = Duration::ZERO;
        self.last = at;
        self.write()
    }

    fn take(&mut self, shot: Shot) -> Result<(), String> {
        if self.now.is_none() {
            (self.last, self.moved) = (shot.at, shot.at);
        }
        self.go_on(shot.at)?;
        let was_pressed = self.now.as_ref().and_then(|n| n.0.pointer).is_some_and(|p| p.1);
        if shot.is_led && !was_pressed {
            self.glide(shot.pointer.map(|p| p.0))?;
        }
        let picture = (self.paint)(&shot, shot.pointer)?;
        if self.now.as_ref().is_none_or(|(_, old)| self.moves(old, &picture)) {
            self.moved = shot.at;
        }
        if shot.is_led {
            let presses = !was_pressed && shot.pointer.is_some_and(|p| p.1);
            self.least = if presses { PRESS } else { STEP };
        }
        self.now = Some((shot, picture));
        Ok(())
    }

    /// Brings the pointer to where it is needed next, before anything happens there.
    fn glide(&mut self, to: Option<Point>) -> Result<(), String> {
        let (Some((shot, _)), Some(to)) = (&self.now, to) else { return Ok(()) };
        let from = shot.pointer.map_or(shot.part.center(), |p| p.0);
        let far = from.distance(to);
        if far < 2.0 {
            return Ok(());
        }
        let steps = ((0.15 + far / 2500.0).min(0.5) * RATE as f32) as u32;
        for step in 1..=steps {
            let part = step as f32 / steps as f32;
            let eased = part * part * (3.0 - 2.0 * part);
            let at = Point::new(from.x + (to.x - from.x) * eased, from.y + (to.y - from.y) * eased);
            let Some((shot, picture)) = &mut self.now else { break };
            shot.pointer = Some((at, false));
            *picture = (self.paint)(shot, shot.pointer)?;
            self.time += Duration::from_secs(1) / RATE;
            self.write()?;
        }
        Ok(())
    }

    /// Whether more than a caret is different.
    fn moves(&self, old: &[u8], new: &[u8]) -> bool {
        let row = self.size.0 as usize * 4;
        let (wide, high) = ((CARET.0 * self.scale) as usize, (CARET.1 * self.scale) as usize);
        let rows: Vec<_> = old.chunks(row).zip(new.chunks(row)).enumerate().filter(|(_, (a, b))| a != b).collect();
        let (Some(first), Some(last)) = (rows.first(), rows.last()) else { return false };
        if last.0 - first.0 >= high {
            return true;
        }
        let (mut left, mut right) = (usize::MAX, 0);
        for (_, (a, b)) in &rows {
            let differs = |i: &usize| a[*i] != b[*i];
            left = left.min((0..row).find(differs).unwrap_or(row) / 4);
            right = right.max((0..row).rev().find(differs).unwrap_or(0) / 4);
        }
        right - left >= wide
    }
}

/// The part of the window in the middle of the picture, smaller if it has grown since the start.
fn paint(shot: &Shot, pointer: Option<(Point, bool)>, size: (u32, u32), scale: f32) -> Result<Vec<u8>, String> {
    let part = shot.part;
    let mut scene = shot.scene.clone();
    scene.scale = scale.min(size.0 as f32 / part.w.max(1.0)).min(size.1 as f32 / part.h.max(1.0));
    if let Some((at, is_pressed)) = pointer {
        scene.prims.extend(arrow(at, is_pressed, scene.size));
    }
    let image = earkeep_framework_render::screenshot(&scene).map_err(|e| e.to_string())?;
    let (wide, high) = (size.0 as usize, size.1 as usize);
    let back = scene.background;
    let mut picture = [back.r, back.g, back.b, 255].repeat(wide * high);
    // Where the part is in the image, how much of it, and where that goes.
    let along = |start: f32, length: f32, there: u32, room: usize| {
        let from = ((start * scene.scale).round().max(0.0) as usize).min(there as usize);
        let count = ((length * scene.scale).round() as usize).min(there as usize - from).min(room);
        (from, count, (room - count) / 2)
    };
    let (left, columns, x) = along(part.x, part.w, image.width(), wide);
    let (top, rows, y) = along(part.y, part.h, image.height(), high);
    let row = image.width() as usize * 4;
    for line in 0..rows {
        let from = (top + line) * row + left * 4;
        let to = ((y + line) * wide + x) * 4;
        picture[to..to + columns * 4].copy_from_slice(&image.rgba()[from..from + columns * 4]);
    }
    Ok(picture)
}

/// The system draws its pointer over the window, not in it.
fn arrow(at: Point, is_pressed: bool, window: (f32, f32)) -> Vec<Prim> {
    const ARROW: &str = "M4 2 L4 19 L8.2 15.2 L10.9 21.4 L13.6 20.2 L10.9 14.2 L16.6 14.2 Z";
    let prim = |shape| Prim {
        shape,
        transform: Affine::IDENTITY,
        clip: Clip::new(Rect::new(0.0, 0.0, window.0, window.1)),
        opacity: 1.0,
        moving: false,
    };
    let color = |r, g, b, a| Color { r, g, b, a };
    // Its tip is at 4, 2 of 24.
    let rect = Rect::new(at.x - 4.0, at.y - 2.0, 24.0, 24.0);
    let icon = |stroke, color| Shape::Icon { path: ARROW.into(), rect, view_box: 24.0, stroke, color };
    let ring = Shape::Quad {
        rect: Rect::new(at.x - 14.0, at.y - 14.0, 28.0, 28.0),
        radii: [14.0; 4],
        fill: Fill::Solid(color(74, 158, 255, 90)),
        border: [2.0; 4],
        border_colors: [color(74, 158, 255, 220); 4],
    };
    let mut all = vec![];
    if is_pressed {
        all.push(prim(ring));
    }
    all.push(prim(icon(Some(3.0), color(255, 255, 255, 255))));
    all.push(prim(icon(None, color(0, 0, 0, 255))));
    all
}

fn encoder(path: &Path, (width, height): (u32, u32)) -> Result<(Child, ChildStdin), String> {
    // An app that was not started from a terminal may not have these in its PATH.
    let places = ["ffmpeg", "/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"];
    let ask = |program: &'static str| {
        Some((program, Command::new(program).args(["-hide_banner", "-encoders"]).output().ok()?))
    };
    let missing =
        "videos are made with ffmpeg, which is not in the PATH of the app: install it and start the app again";
    let (program, encoders) = places.into_iter().find_map(ask).ok_or(missing)?;
    let mut command = Command::new(program);
    command.args(["-hide_banner", "-loglevel", "error", "-n", "-f", "rawvideo", "-pixel_format", "rgba"]);
    command.args(["-video_size", &format!("{width}x{height}"), "-framerate", &RATE.to_string(), "-i", "pipe:0"]);
    // Without it, ffmpeg picks the best it has. It is the one that keeps small letters sharp.
    if String::from_utf8_lossy(&encoders.stdout).contains(" libx264 ") {
        command.args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "18"]);
    }
    // Players take it for this, whatever it is.
    command.args(["-vf", "scale=out_color_matrix=bt709:out_range=tv", "-pix_fmt", "yuv420p"]);
    command.args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]);
    command.args(["-movflags", "+faststart"]).arg(path);
    command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|e: io::Error| format!("{program}: {e}"))?;
    let input = child.stdin.take().ok_or("ffmpeg takes no input")?;
    Ok((child, input))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (u32, u32) = (100, 100);

    fn shot(at: u64, shade: u8) -> Shot {
        let scene = Scene { background: Color { r: shade, g: 0, b: 0, a: 255 }, ..Scene::default() };
        let part = Rect::new(0.0, 0.0, 100.0, 100.0);
        Shot { at: Duration::from_millis(at), scene, part, pointer: None, is_led: false }
    }
    /// One pixel a frame is enough to tell what was seen: its shade, and where the pointer was.
    fn film(shots: Vec<Shot>, end: u64, keeps_pauses: bool) -> Vec<(u8, u8, bool)> {
        let paint = |shot: &Shot, pointer: Option<(Point, bool)>| {
            let (x, down) = pointer.map_or((0, false), |(p, down)| (p.x as u8, down));
            Ok([shot.scene.background.r, x, down as u8, 255].repeat((SIZE.0 * SIZE.1) as usize))
        };
        let mut out = vec![];
        let mut film = Film::new(&mut out, paint, SIZE, 1.0, keeps_pauses);
        shots.into_iter().for_each(|s| film.take(s).unwrap());
        film.go_on(Duration::from_millis(end)).unwrap();
        out.chunks((SIZE.0 * SIZE.1 * 4) as usize).map(|p| (p[0], p[1], p[2] == 1)).collect()
    }

    #[test]
    fn frames_are_seen_for_as_long_as_they_were_there() {
        let seen = film(vec![shot(5000, 1), shot(5100, 2), shot(5600, 3)], 5700, false);
        let count = |shade| seen.iter().filter(|s| s.0 == shade).count();
        assert_eq!([count(1), count(2), count(3)], [6, 30, 6]);
    }
    #[test]
    fn what_stands_still_is_cut_unless_it_is_wanted() {
        let shots = || vec![shot(0, 1), shot(9000, 1), shot(20_000, 2)];
        assert_eq!(film(shots(), 20_500, false).len(), 60 + 30);
        assert_eq!(film(shots(), 20_500, true).len(), 1230);
    }
    #[test]
    fn a_caret_is_nothing_that_moves() {
        let film = Film::new(vec![], |_: &Shot, _| Ok(vec![]), SIZE, 1.0, false);
        let blank = vec![0; 40_000];
        let with = |wide: usize, high: usize| {
            let mut new = blank.clone();
            (0..high).for_each(|y| new[(y + 10) * 400 + 80..][..wide * 4].fill(9));
            film.moves(&blank, &new)
        };
        assert_eq!([with(0, 0), with(2, 20), with(12, 20), with(2, 80)], [false, false, true, true]);
    }
    #[test]
    fn a_click_of_an_agent_can_be_followed() {
        let led =
            |at, shade, x, down| Shot { pointer: Some((Point::new(x, 50.0), down)), is_led: true, ..shot(at, shade) };
        // All in a few milliseconds, as an agent does it.
        let seen = film(vec![shot(0, 1), led(100, 2, 90.0, true), led(103, 3, 90.0, false)], 120, false);
        let glide: Vec<_> = seen.iter().filter(|s| s.0 == 1 && s.1 > 0).map(|s| s.1).collect();
        assert!(glide.len() > 5 && glide.is_sorted() && glide.last() == Some(&90), "{glide:?}");
        assert!(seen.iter().all(|s| s.0 != 1 || !s.2), "not pressed before it is there");
        let pressed = seen.iter().filter(|s| s.2).count();
        assert!((7..=8).contains(&pressed), "{pressed}");
        assert_eq!(seen.last(), Some(&(3, 90, false)));
    }
}
