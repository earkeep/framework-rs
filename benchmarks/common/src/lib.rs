//! What every contestant draws, and how it is timed.
//!
//! A contestant implements [`Subject`]. Everything else is here, so that all of them get the
//! same scene, the same changes and the same clock.

use std::time::{Duration, Instant};

/// In points. Every contestant draws two pixels for each, as on a Retina display.
pub const SIZE: (u32, u32) = (1200, 800);
pub const SCALE: f32 = 2.0;
pub const FONT: &str = "Arial";
#[cfg(target_os = "macos")]
pub const FONT_FILE: &str = "/System/Library/Fonts/Supplemental/Arial.ttf";
#[cfg(target_os = "windows")]
pub const FONT_FILE: &str = "C:\\Windows\\Fonts\\arial.ttf";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const FONT_FILE: &str = "/usr/share/fonts/truetype/msttcorefonts/Arial.ttf";

pub const INK: u32 = 0x1f2430;
pub const FAINT: u32 = 0x6b7280;
pub const PAPER: u32 = 0xffffff;
pub const LINE: u32 = 0xd5d9e0;
const CELLS: [u32; 5] = [0xe8f0fe, 0xe6f4ea, 0xfef7e0, 0xfce8e6, 0xf3e8fd];
const MARKS: [u32; 5] = [0x1a73e8, 0x188038, 0xe37400, 0xd93025, 0x9334e6];

/// 20 lines of 20 cells that share the width. Each has a border, round corners and a label.
pub const COLUMNS: usize = 20;
pub const LINES: usize = 20;
pub const GAP: f32 = 6.0;
pub const CELL_HEIGHT: f32 = 33.0;
pub const CELL_RADIUS: f32 = 6.0;
pub const CELL_TEXT: f32 = 12.0;

/// 1000 rows in a scrolling box. Each has a round mark and three texts.
pub const ROWS: usize = 1000;
pub const ROW_HEIGHT: f32 = 36.0;
pub const ROW_TEXT: f32 = 14.0;
pub const MARK: f32 = 20.0;
pub const NAME_WIDTH: f32 = 200.0;
pub const FIGURE_WIDTH: f32 = 80.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Grid,
    List,
}

pub struct Row {
    pub name: String,
    pub subject: String,
    pub figure: String,
}

pub struct Data {
    pub labels: Vec<String>,
    pub rows: Vec<Row>,
}
impl Data {
    fn new() -> Self {
        let rows = (0..ROWS).map(|i| Row {
            name: format!("Sender {i}"),
            subject: format!("About item {} of order {}, with some more words to read", i * 7 % 100, i * 31 % 997),
            figure: format!("{} kB", i * 37 % 900 + 10),
        });
        Self { labels: (0..COLUMNS * LINES).map(|i| label(i, 0)).collect(), rows: rows.collect() }
    }
}
fn label(i: usize, round: usize) -> String {
    format!("{:04}", (i * 37 + round * 101) % 10_000)
}
pub fn cell_color(i: usize) -> u32 {
    CELLS[(i + i / COLUMNS) % CELLS.len()]
}
pub fn mark_color(i: usize) -> u32 {
    MARKS[i % MARKS.len()]
}
pub fn rgb(color: u32) -> [u8; 3] {
    [(color >> 16) as u8, (color >> 8) as u8, color as u8]
}

/// A framework that draws the scenes.
pub trait Subject: Sized {
    const NAME: &'static str;
    /// The device and what an app has once, however many windows it opens.
    type Gpu;
    fn open() -> Self::Gpu;

    fn new(gpu: &Self::Gpu, scene: Scene, data: &Data) -> Self;
    /// The labels with these numbers are different now.
    fn change(&mut self, changed: &[usize], data: &Data);
    fn scroll(&mut self, y: f32);
    /// In points.
    fn resize(&mut self, size: (u32, u32));
    /// Does everything that a frame needs, up to handing the work to the GPU.
    fn draw(&mut self, data: &Data);
    /// Returns when the GPU has finished.
    fn wait(&mut self);
    /// The last frame as RGBA. It is not timed.
    fn pixels(&mut self) -> (u32, u32, Vec<u8>);
}

/// The version of a package in a contestant's `Cargo.lock`.
fn version<'a>(lock: &'a str, package: &str) -> &'a str {
    let at = lock.find(&format!("name = \"{package}\"\n")).unwrap_or_else(|| panic!("no `{package}` in Cargo.lock"));
    lock[at..].split('"').nth(3).expect("a version follows the name")
}

/// The whole program of a contestant.
///
/// - `picture <file prefix>` saves what it draws, to see that everyone draws the same.
/// - `first` times the very first picture of the program, with its shaders and fonts.
/// - without arguments it times all else, and prints a line of JSON for each.
pub fn main<S: Subject>(lock: &str, package: &str) {
    let mut args = std::env::args().skip(1);
    let gpu = S::open();
    let what = args.next();
    if what.as_deref() == Some("picture") {
        return pictures::<S>(&gpu, &args.next().expect("where to save it"));
    }
    let version = version(lock, package);
    let print = |what: &str, frames: &[(Duration, Duration)]| {
        let (cpu, total): (Vec<_>, Vec<_>) = frames.iter().copied().unzip();
        let (cpu, total) = (Summary::of(cpu), Summary::of(total));
        println!(
            r#"{{"name":"{}","version":"{version}","what":"{what}","frames":{},"cpu":{:.4},"cpu95":{:.4},"total":{:.4},"total95":{:.4}}}"#,
            S::NAME,
            frames.len(),
            cpu.median,
            cpu.high,
            total.median,
            total.high,
        );
    };

    let mut data = Data::new();
    let mut grid = None;
    let first = time(&mut grid, |grid| grid.insert(S::new(&gpu, Scene::Grid, &data)).draw(&data));
    if what.as_deref() == Some("first") {
        return print("first", &[first]);
    }

    let mut round = 0;
    print(
        "one",
        &frames(&mut grid, |grid| {
            round += 1;
            let i = round * 7 % data.labels.len();
            data.labels[i] = label(i, round);
            grid.change(&[i], &data);
            grid.draw(&data);
        }),
    );
    let all: Vec<usize> = (0..data.labels.len()).collect();
    print(
        "all",
        &frames(&mut grid, |grid| {
            round += 1;
            for i in &all {
                data.labels[*i] = label(*i, round);
            }
            grid.change(&all, &data);
            grid.draw(&data);
        }),
    );
    print(
        "resize",
        &frames(&mut grid, |grid| {
            round += 1;
            grid.resize((SIZE.0 - (round % 50) as u32 * 4, SIZE.1));
            grid.draw(&data);
        }),
    );
    drop(grid);

    let mut list = Some(S::new(&gpu, Scene::List, &data));
    print(
        "scroll",
        &frames(&mut list, |list| {
            round += 1;
            list.scroll((round * 11 % 30_000) as f32);
            list.draw(&data);
        }),
    );
}

fn time<S: Subject>(subject: &mut Option<S>, frame: impl FnOnce(&mut Option<S>)) -> (Duration, Duration) {
    let start = Instant::now();
    frame(subject);
    let cpu = start.elapsed();
    subject.as_mut().expect("the frame drew something").wait();
    (cpu, start.elapsed())
}

/// Draws one frame after the other, each when the one before is finished.
fn frames<S: Subject>(subject: &mut Option<S>, mut frame: impl FnMut(&mut S)) -> Vec<(Duration, Duration)> {
    const WARM_UP: usize = 60;
    const FRAMES: usize = 600;
    let mut one = || time(subject, |s| frame(s.as_mut().expect("it was made before")));
    for _ in 0..WARM_UP {
        one();
    }
    (0..FRAMES).map(|_| one()).collect()
}

struct Summary {
    median: f64,
    high: f64,
}
impl Summary {
    fn of(mut times: Vec<Duration>) -> Self {
        times.sort();
        let at = |part: f64| times[((times.len() - 1) as f64 * part).round() as usize].as_secs_f64() * 1000.0;
        Self { median: at(0.5), high: at(0.95) }
    }
}

fn pictures<S: Subject>(gpu: &S::Gpu, prefix: &str) {
    let mut data = Data::new();
    let save = |subject: &mut S, what: &str| {
        subject.wait();
        let (width, height, rgba) = subject.pixels();
        let file = std::fs::File::create(format!("{prefix}-{what}.png")).expect("the picture can be saved");
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.write_header().and_then(|mut w| w.write_image_data(&rgba)).expect("the picture can be saved");
    };
    let mut grid = S::new(gpu, Scene::Grid, &data);
    grid.draw(&data);
    save(&mut grid, "grid");
    // The same steps as when it is timed: a change and a new size have to be seen.
    data.labels[0] = "9999".into();
    grid.change(&[0], &data);
    grid.resize((900, SIZE.1));
    grid.draw(&data);
    save(&mut grid, "changed");
    let mut list = S::new(gpu, Scene::List, &data);
    list.draw(&data);
    list.scroll(1000.0);
    list.draw(&data);
    save(&mut list, "list");
}
