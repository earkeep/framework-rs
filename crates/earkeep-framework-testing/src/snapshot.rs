use std::{env, fs, path::Path, path::PathBuf};

use earkeep_framework_scene::Image;

fn updates() -> bool {
    env::var_os("UPDATE_SNAPSHOTS").is_some()
}
fn place(name: &str, extension: &str) -> PathBuf {
    let root = env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from).unwrap_or_default();
    root.join("tests/snapshots").join(format!("{name}.{extension}"))
}
fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().expect("has a folder")).expect("the snapshots' folder can be made");
    fs::write(path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// Compares text with `tests/snapshots/<name>.txt`. `UPDATE_SNAPSHOTS=1` writes it instead.
#[track_caller]
pub fn assert_text(name: &str, text: &str) {
    let path = place(name, "txt");
    if updates() {
        return write(&path, text.as_bytes());
    }
    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("there is no {} yet; UPDATE_SNAPSHOTS=1 writes it", path.display()));
    if let Some((i, (a, b))) = expected.lines().zip(text.lines()).enumerate().find(|(_, (a, b))| a != b) {
        panic!("{} differs in line {}:\n  was: {a}\n  now: {b}", path.display(), i + 1);
    }
    assert_eq!(expected.lines().count(), text.lines().count(), "{} has another length", path.display());
}

/// Compares an image with `tests/snapshots/<name>.png`. A few pixels may differ a little, since
/// fonts are not drawn exactly alike everywhere.
#[track_caller]
pub fn assert_screenshot(name: &str, image: &Image) {
    let path = place(name, "png");
    if updates() {
        return write(&path, &image.to_png());
    }
    let expected =
        fs::read(&path).unwrap_or_else(|_| panic!("there is no {} yet; UPDATE_SNAPSHOTS=1 writes it", path.display()));
    let expected = Image::from_png(&expected).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let new = path.with_extension("new.png");
    if (expected.width(), expected.height()) != (image.width(), image.height()) {
        write(&new, &image.to_png());
        panic!("{} has another size", path.display());
    }
    let differs = |(a, b): (&[u8], &[u8])| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 24);
    let count = expected.rgba().chunks(4).zip(image.rgba().chunks(4)).filter(|p| differs(*p)).count();
    let allowed = (image.width() * image.height()) as usize / 1000;
    if count > allowed {
        write(&new, &image.to_png());
        panic!("{count} pixels differ from {}; see {}", path.display(), new.display());
    }
}
