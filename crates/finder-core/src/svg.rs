//! SVG previews: the picture an `.svg` file draws, made by a separate program, as PDF pages and video frames are.
//! The program is `rsvg-convert` (package librsvg2-bin), or else an `ffmpeg` built with librsvg; both draw with
//! the same library. See `docs/plans/2026-12-28-svg-preview.md`, and
//! `docs/findings/2026-12-28-svg-preview-programs.md` for what each program does with a file, and how fast.
//!
//! Paths are passed to the programs as they are, so they should be absolute, as for `video`.

use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use image::{DynamicImage, ImageFormat, RgbImage, RgbaImage};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::Limits;
use crate::tool::{self, Output, ToolError};

/// The file extension shown as an SVG picture. `.svgz`, the same compressed, isn't read.
pub const EXTENSION: &str = "svg";

/// An SVG file drawn as a picture.
#[derive(Debug)]
pub struct Drawn {
    /// The picture on white, fitted to a square of `Limits::max_image_side` pixels.
    pub image: RgbImage,
    /// The size the file gives itself, in pixels (`own_size`), if it gives one.
    pub size: Option<(u32, u32)>,
}

/// Time limit for the program. The finding's slowest file, 0.9 MB of paths, took 0.74 s.
const TOOL_TIMEOUT: Duration = Duration::from_secs(10);

/// How much of a file is read to find the size it gives itself: its first element comes early.
const HEAD: u64 = 64 << 10;

/// How to install `rsvg-convert`, for the message when nothing can draw an SVG.
#[cfg(target_os = "macos")]
const INSTALL_RSVG: &str = "brew install librsvg";
#[cfg(not(target_os = "macos"))]
const INSTALL_RSVG: &str = "package librsvg2-bin";

/// Why there's no picture when no program can draw one. It follows "as text: " in the preview's header.
fn missing() -> String {
    format!("drawing it needs rsvg-convert ({INSTALL_RSVG})")
}

/// Draws `path` with `rsvg-convert`, or with `ffmpeg` where that isn't installed. `ToolError::Missing` means
/// that neither can: there's no `rsvg-convert`, and no `ffmpeg` or one built without librsvg.
pub fn draw(path: &Path, limits: &Limits, cancel: &dyn Fn() -> bool) -> Result<Drawn, ToolError> {
    draw_with("rsvg-convert", "ffmpeg", path, limits, cancel)
}

fn draw_with(
    rsvg: &str,
    ffmpeg: &str,
    path: &Path,
    limits: &Limits,
    cancel: &dyn Fn() -> bool,
) -> Result<Drawn, ToolError> {
    let size = own_size(path);
    let image = match with_rsvg(rsvg, path, limits, cancel) {
        Err(ToolError::Missing(_)) => with_ffmpeg(ffmpeg, path, size, limits, cancel),
        other => other,
    };
    let image = image.map_err(|e| explain(e, path))?;
    // Both were asked for a picture that fits; one that came back bigger is shrunk as other pictures are.
    let side = limits.max_image_side;
    let image = if image.width() > side || image.height() > side {
        DynamicImage::ImageRgb8(image).thumbnail(side, side).into_rgb8()
    } else {
        image
    };
    let whole = |v: f64| v.round().max(1.0) as u32;
    Ok(Drawn { image, size: size.map(|(w, h)| (whole(w), whole(h))) })
}

/// The most a program may write: a picture that fills the square, with transparency, and its header.
fn max_out(limits: &Limits) -> usize {
    let side = limits.max_image_side as usize;
    side * side * 4 + (64 << 10)
}

/// `rsvg-convert` fits the picture to the square itself, keeping its shape whatever the file says about its
/// size (`-a`), and puts it on white (`-b`). It writes a PNG: 50 ms for a small file in the finding.
fn with_rsvg(program: &str, path: &Path, limits: &Limits, cancel: &dyn Fn() -> bool) -> Result<RgbImage, ToolError> {
    let side = limits.max_image_side.to_string();
    let mut cmd = Command::new(program);
    cmd.args(["-a", "-w", &side, "-h", &side, "-b", "white", "-f", "png"]).arg(path);
    let out = tool::run(cmd, max_out(limits), Some(TOOL_TIMEOUT), cancel, &missing())?;
    Ok(read(&out, ImageFormat::Png)?.into_rgb8())
}

/// `ffmpeg` has to be told the picture's size: it knows a file's shape only when the file has a `width` and a
/// `height`, and draws a file with just a `viewBox` into whatever box it's given (finding). So `size`, read
/// from the file, is fitted to the square here. Its picture has transparency, and is put on white here.
fn with_ffmpeg(
    program: &str,
    path: &Path,
    size: Option<(f64, f64)>,
    limits: &Limits,
    cancel: &dyn Fn() -> bool,
) -> Result<RgbImage, ToolError> {
    let (w, h) = fit(size, limits.max_image_side);
    let mut cmd = Command::new(program);
    // Naming the decoder makes an ffmpeg built without librsvg say so, instead of failing some other way.
    cmd.args(["-v", "error", "-nostdin", "-c:v", "librsvg"])
        .args(["-width", &w.to_string(), "-height", &h.to_string(), "-keep_ar", "0", "-i"])
        .arg(path)
        // PAM on stdout: raw pixels like the PPM of PDF pages and video frames, with the transparency kept.
        .args(["-frames:v", "1", "-f", "image2pipe", "-c:v", "pam", "-"]);
    let out = match tool::run(cmd, max_out(limits), Some(TOOL_TIMEOUT), cancel, &missing()) {
        // No broken file makes ffmpeg say this, only a decoder it wasn't built with.
        Err(ToolError::Failed(msg)) if msg.contains("Unknown decoder") => return Err(ToolError::Missing(missing())),
        other => other?,
    };
    Ok(on_white(&read(&out, ImageFormat::Pnm)?.into_rgba8()))
}

/// The picture a program wrote.
fn read(out: &Output, format: ImageFormat) -> Result<DynamicImage, ToolError> {
    if out.truncated {
        return Err(ToolError::Failed("picture too large to show".into()));
    }
    if out.stdout.is_empty() {
        return Err(ToolError::Failed("nothing was drawn".into()));
    }
    image::load_from_memory_with_format(&out.stdout, format)
        .map_err(|e| ToolError::Failed(format!("can't read the picture: {e}")))
}

/// The size in pixels of a picture shaped like `size` that fits a square of `side` pixels, touching it on its
/// longer side. The whole square if the shape isn't known.
fn fit(size: Option<(f64, f64)>, side: u32) -> (u32, u32) {
    let Some((w, h)) = size else { return (side, side) };
    let scale = f64::from(side) / w.max(h);
    let px = |v: f64| ((v * scale).round() as u32).clamp(1, side);
    (px(w), px(h))
}

/// ffmpeg's picture on white. Its colours are already multiplied by their alpha (half-clear red is 128, 0, 0,
/// 128 in the finding), so each channel is the colour plus what's left of white.
fn on_white(img: &RgbaImage) -> RgbImage {
    let mut out = Vec::with_capacity(img.as_raw().len() / 4 * 3);
    for [r, g, b, a] in img.as_raw().as_chunks::<4>().0 {
        let white = 255 - a;
        out.extend([r, g, b].map(|c| c.saturating_add(white)));
    }
    RgbImage::from_raw(img.width(), img.height(), out).expect("three bytes for each pixel")
}

/// A program's message without the parts that are the program's own. `rsvg-convert` names the file ("Error
/// reading SVG /a/logo.svg: XML parse error: …", "The SVG /a/logo.svg has no dimensions"), and ffmpeg starts
/// with the part of it that wrote the message ("[librsvg @ 0x637f…] Error parsing svg: XML parse error: …").
fn explain(e: ToolError, path: &Path) -> ToolError {
    let ToolError::Failed(msg) = e else { return e };
    let msg = msg.replace(&format!(" {}", path.display()), "");
    let msg = match msg.split_once("] ") {
        Some((part, rest)) if part.starts_with('[') && part.contains(" @ ") => rest,
        _ => &msg,
    };
    let msg = ["Error reading SVG: ", "Error parsing svg: "].iter().find_map(|p| msg.strip_prefix(p)).unwrap_or(msg);
    ToolError::Failed(msg.to_owned())
}

/// The size an SVG file gives itself, in pixels: its `width` and `height`, or else its `viewBox`. With only one
/// of `width` and `height`, the other follows the `viewBox`'s shape. `None` if it states no size, as a file
/// with percentages and no `viewBox`, or if it isn't an SVG.
pub fn own_size(path: &Path) -> Option<(f64, f64)> {
    let mut head = Vec::new();
    File::open(path).ok()?.take(HEAD).read_to_end(&mut head).ok()?;
    parse_size(&String::from_utf8_lossy(&head))
}

/// `own_size` for the start of a file's text: the size on its first element, after any declaration, DOCTYPE and
/// comments.
fn parse_size(xml: &str) -> Option<(f64, f64)> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(e) | Event::Empty(e) => return root_size(&e),
            Event::Eof => return None,
            _ => {}
        }
    }
}

fn root_size(e: &BytesStart) -> Option<(f64, f64)> {
    if e.local_name().as_ref() != "svg" {
        return None;
    }
    let attr = |name: &str| {
        e.attributes().with_checks(false).flatten().find(|a| a.key.as_ref() == name).map(|a| a.value.into_owned())
    };
    let length = |name: &str| attr(name).and_then(|v| pixels(&v));
    // "min-x min-y width height", with spaces or commas between.
    let view_box = attr("viewBox").and_then(|v| {
        let n: Vec<f64> =
            v.split([' ', ',', '\t', '\n', '\r']).filter(|s| !s.is_empty()).flat_map(str::parse).collect();
        (n.len() == 4 && n[2] > 0.0 && n[3] > 0.0).then(|| (n[2], n[3]))
    });
    match (length("width"), length("height"), view_box) {
        (Some(w), Some(h), _) => Some((w, h)),
        (Some(w), None, Some((vw, vh))) => Some((w, w * vh / vw)),
        (None, Some(h), Some((vw, vh))) => Some((h * vw / vh, h)),
        (None, None, view_box) => view_box,
        _ => None,
    }
}

/// A length such as "64", "100px" or "10cm" in pixels, 96 to the inch as CSS has it. `None` for a percentage,
/// for a unit that depends on the font (`em`, `ex`), and for zero or less.
fn pixels(value: &str) -> Option<f64> {
    const UNITS: [(&str, f64); 6] =
        [("px", 1.0), ("pt", 96.0 / 72.0), ("pc", 16.0), ("mm", 96.0 / 25.4), ("cm", 96.0 / 2.54), ("in", 96.0)];
    let value = value.trim();
    let (number, scale) =
        UNITS.iter().find_map(|(unit, scale)| value.strip_suffix(unit).map(|n| (n, *scale))).unwrap_or((value, 1.0));
    let n: f64 = number.trim().parse().ok()?;
    (n.is_finite() && n > 0.0).then_some(n * scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::Instant;

    fn data(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
    }

    const NEVER: &dyn Fn() -> bool = &|| false;

    /// A program that isn't installed, to make `draw_with` use the other one, or neither.
    const NONE: &str = "tos-no-such-program";

    /// The programs that are installed and can draw an SVG, as (`rsvg-convert`, `ffmpeg`) pairs for `draw_with`
    /// that use one each. Tests that draw run once for each, and say which are skipped.
    fn programs() -> Vec<(&'static str, &'static str)> {
        let mut found = Vec::new();
        if Command::new("rsvg-convert").arg("--version").output().is_ok() {
            found.push(("rsvg-convert", NONE));
        } else {
            eprintln!("skipped: rsvg-convert isn't installed");
        }
        let decoders = Command::new("ffmpeg").args(["-hide_banner", "-decoders"]).output();
        if decoders.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("librsvg")) {
            found.push((NONE, "ffmpeg"));
        } else {
            eprintln!("skipped: ffmpeg isn't installed, or was built without librsvg");
        }
        found
    }

    /// A stand-in for a program: a shell script at `dir`/`name`. It's written by another program: a file this
    /// process had open for writing can be "busy" when run, if a test on another thread forked meanwhile.
    fn script(dir: &Path, name: &str, body: &str) -> String {
        let file = dir.join(name);
        let write = r#"printf '#!/bin/sh\n%s\n' "$2" > "$1" && chmod +x "$1""#;
        assert!(Command::new("sh").args(["-c", write, "sh"]).arg(&file).arg(body).status().unwrap().success());
        file.to_str().unwrap().to_owned()
    }

    #[test]
    fn reads_the_size_a_file_gives_itself() {
        let size = |attrs: &str| parse_size(&format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {attrs}><g/></svg>"#));
        // Only a viewBox, as the site's logo has.
        assert_eq!(size(r#"viewBox="0 0 64 64""#), Some((64.0, 64.0)));
        assert_eq!(size(r#"viewBox="-10,-10, 200.5 ,100""#), Some((200.5, 100.0)));
        // A width and a height win over the viewBox.
        assert_eq!(size(r#"width="100px" height="300px" viewBox="0 0 10 30""#), Some((100.0, 300.0)));
        assert_eq!(size(r#"width="200" height="100""#), Some((200.0, 100.0)));
        // Units become pixels: rsvg-convert drew this file 378 × 189 in the finding.
        let (w, h) = size(r#"width="10cm" height="5cm" viewBox="0 0 200 100""#).unwrap();
        assert_eq!((w.round(), h.round()), (378.0, 189.0));
        assert_eq!(size(r#"width="1in" height="72pt""#), Some((96.0, 96.0)));
        // Percentages say nothing, so the viewBox decides.
        assert_eq!(size(r#"width="100%" height="100%" viewBox="0 0 300 100""#), Some((300.0, 100.0)));
        // One of the two: the other follows the viewBox's shape.
        assert_eq!(size(r#"width="600" viewBox="0 0 300 100""#), Some((600.0, 200.0)));
        assert_eq!(size(r#"height="50" viewBox="0 0 300 100""#), Some((150.0, 50.0)));
        // Nothing to go by.
        assert_eq!(size(""), None);
        assert_eq!(size(r#"width="100%" height="100%""#), None);
        assert_eq!(size(r#"width="200""#), None);
        assert_eq!(size(r#"width="2em" height="1em""#), None);
        assert_eq!(size(r#"width="0" height="0" viewBox="0 0 0 0""#), None);
    }

    #[test]
    fn the_size_is_on_the_first_element() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?>
            <!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">
            <!-- <svg width="1" height="1"> in a comment isn't it -->
            <svg:svg xmlns:svg="http://www.w3.org/2000/svg" width="20" height="10"><svg:svg width="5" height="5"/></svg:svg>"#;
        assert_eq!(parse_size(xml), Some((20.0, 10.0)));
        assert_eq!(parse_size(r#"<svg viewBox="0 0 8 4"/>"#), Some((8.0, 4.0)));
        // Not an SVG, not XML, cut off in the first tag, or empty.
        assert_eq!(parse_size(r#"<html width="20" height="10"></html>"#), None);
        assert_eq!(parse_size("just some words"), None);
        assert_eq!(parse_size(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" wid"#), None);
        assert_eq!(parse_size(""), None);
        assert_eq!(own_size(&data("shapes.svg")), Some((200.0, 100.0)));
        assert_eq!(own_size(&data("no-such-file.svg")), None);
    }

    #[test]
    fn fits_the_square() {
        assert_eq!(fit(Some((64.0, 64.0)), 1600), (1600, 1600));
        assert_eq!(fit(Some((200.0, 100.0)), 1600), (1600, 800));
        assert_eq!(fit(Some((100.0, 300.0)), 1600), (533, 1600));
        // Bigger than the square, and far from square.
        assert_eq!(fit(Some((4000.0, 1000.0)), 1600), (1600, 400));
        assert_eq!(fit(Some((10_000.0, 1.0)), 1600), (1600, 1));
        // A file that states no size is drawn into the whole square.
        assert_eq!(fit(None, 1600), (1600, 1600));
    }

    #[test]
    fn puts_ffmpegs_picture_on_white() {
        // Half-clear red, opaque black and nothing, as ffmpeg writes them: multiplied by their alpha.
        let img = RgbaImage::from_raw(3, 1, vec![128, 0, 0, 128, 0, 0, 0, 255, 0, 0, 0, 0]).unwrap();
        assert_eq!(on_white(&img).into_raw(), [255, 127, 127, 0, 0, 0, 255, 255, 255]);
    }

    #[test]
    fn messages_lose_the_programs_own_parts() {
        let path = Path::new("/a/my logo.svg");
        let said = |msg: &str| explain(ToolError::Failed(msg.into()), path).to_string();
        assert_eq!(
            said("Error reading SVG /a/my logo.svg: XML parse error: Input file is too short"),
            "XML parse error: Input file is too short"
        );
        assert_eq!(said("The SVG /a/my logo.svg has no dimensions"), "The SVG has no dimensions");
        assert_eq!(
            said("[librsvg @ 0x637f1adb7fc0] Error parsing svg: XML parse error: Premature end of data"),
            "XML parse error: Premature end of data"
        );
        assert_eq!(said("[in#0 @ 0x55ea] Error opening input: Invalid data"), "Error opening input: Invalid data");
        assert_eq!(said("[plain] text"), "[plain] text");
        assert!(matches!(explain(ToolError::TimedOut, path), ToolError::TimedOut));
    }

    #[test]
    fn draws_a_file() {
        for (rsvg, ffmpeg) in programs() {
            let which = format!("{rsvg} {ffmpeg}");
            // Only a viewBox, 200 × 100: the left half blue, a half-clear red square in the right half, the rest
            // empty.
            let drawn = draw_with(rsvg, ffmpeg, &data("shapes.svg"), &Limits::default(), NEVER).unwrap();
            assert_eq!(drawn.size, Some((200, 100)), "{which}");
            let img = drawn.image;
            assert_eq!((img.width(), img.height()), (1600, 800), "{which}");
            assert_eq!(img.get_pixel(400, 400).0, [0, 0, 255], "{which}");
            // Empty parts are white, and the half-clear red is pink on it.
            assert_eq!(img.get_pixel(1500, 50).0, [255, 255, 255], "{which}");
            let pink = img.get_pixel(1200, 400).0;
            assert!(pink[0] == 255 && (126..=129).contains(&pink[1]) && pink[1] == pink[2], "{which}: {pink:?}");

            // A smaller limit makes a smaller picture of the same shape.
            let limits = Limits { max_image_side: 64, ..Limits::default() };
            let img = draw_with(rsvg, ffmpeg, &data("shapes.svg"), &limits, NEVER).unwrap().image;
            assert_eq!((img.width(), img.height()), (64, 32), "{which}");

            // A declaration and a DOCTYPE first, then a width and a height: taller than wide, green all over.
            let limits = Limits { max_image_side: 300, ..Limits::default() };
            let drawn = draw_with(rsvg, ffmpeg, &data("tall.svg"), &limits, NEVER).unwrap();
            assert_eq!(drawn.size, Some((100, 300)), "{which}");
            assert_eq!((drawn.image.width(), drawn.image.height()), (100, 300), "{which}");
            assert_eq!(drawn.image.get_pixel(50, 150).0, [0, 170, 0], "{which}");
        }
    }

    #[test]
    fn a_file_that_states_no_size_is_still_drawn() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nosize.svg");
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg"><rect x="10" y="10" width="200" height="50" fill="#d00"/></svg>"##;
        std::fs::write(&path, svg).unwrap();
        for (rsvg, ffmpeg) in programs() {
            let drawn = draw_with(rsvg, ffmpeg, &path, &Limits::default(), NEVER).unwrap();
            assert_eq!(drawn.size, None, "{rsvg} {ffmpeg}");
            let img = drawn.image;
            assert!(img.width() == 1600 && img.height() <= 1600, "{rsvg} {ffmpeg}: {}×{}", img.width(), img.height());
            assert!(img.pixels().any(|p| p.0[0] > 200 && p.0[1] < 20 && p.0[2] < 20), "{rsvg} {ffmpeg}: no red");
        }
    }

    #[test]
    fn broken_files_say_why() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("broken.svg");
        std::fs::write(&path, r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect width="50" hei"#)
            .unwrap();
        for (rsvg, ffmpeg) in programs() {
            // The wording is libxml2's, so only its start is checked, and that the file's path and ffmpeg's
            // "[librsvg @ 0x…]" are gone.
            match draw_with(rsvg, ffmpeg, &path, &Limits::default(), NEVER) {
                Err(ToolError::Failed(msg)) => assert!(msg.starts_with("XML parse error"), "{rsvg} {ffmpeg}: {msg}"),
                other => panic!("{rsvg} {ffmpeg}: {other:?}"),
            }
        }
    }

    #[test]
    fn no_program_to_draw_with() {
        // Neither is installed.
        match draw_with(NONE, NONE, &data("shapes.svg"), &Limits::default(), NEVER) {
            Err(ToolError::Missing(msg)) => assert!(msg.starts_with("drawing it needs rsvg-convert ("), "{msg}"),
            other => panic!("{other:?}"),
        }
        // No rsvg-convert, and an ffmpeg built without librsvg, which says so in these words.
        let dir = tempfile::tempdir().unwrap();
        let ffmpeg = script(dir.path(), "ffmpeg", r#"echo "Unknown decoder 'librsvg'" >&2; exit 1"#);
        match draw_with(NONE, &ffmpeg, &data("shapes.svg"), &Limits::default(), NEVER) {
            Err(ToolError::Missing(msg)) => assert!(msg.starts_with("drawing it needs rsvg-convert ("), "{msg}"),
            other => panic!("{other:?}"),
        }
        // An rsvg-convert that fails isn't a reason to try ffmpeg: the two draw with the same library.
        let rsvg = script(dir.path(), "rsvg-convert", r#"echo "The SVG ${10} has no dimensions" >&2; exit 1"#);
        let ffmpeg = script(dir.path(), "ffmpeg-untouched", "exit 0");
        match draw_with(&rsvg, &ffmpeg, &data("shapes.svg"), &Limits::default(), NEVER) {
            Err(ToolError::Failed(msg)) => assert_eq!(msg, "The SVG has no dimensions"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_program_that_writes_nothing_or_too_much() {
        let dir = tempfile::tempdir().unwrap();
        let quiet = script(dir.path(), "quiet", "exit 0");
        match draw_with(&quiet, NONE, &data("shapes.svg"), &Limits::default(), NEVER) {
            Err(ToolError::Failed(msg)) => assert_eq!(msg, "nothing was drawn"),
            other => panic!("{other:?}"),
        }
        let loud = script(dir.path(), "loud", "exec yes");
        let limits = Limits { max_image_side: 16, ..Limits::default() };
        match draw_with(&loud, NONE, &data("shapes.svg"), &limits, NEVER) {
            Err(ToolError::Failed(msg)) => assert_eq!(msg, "picture too large to show"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_newer_request_stops_it() {
        // An rsvg-convert that never finishes stands in for a slow file.
        let dir = tempfile::tempdir().unwrap();
        let slow = script(dir.path(), "rsvg-convert", "exec sleep 5");
        let flag = AtomicBool::new(false);
        let start = Instant::now();
        thread::scope(|s| {
            s.spawn(|| {
                thread::sleep(Duration::from_millis(30));
                flag.store(true, Ordering::Relaxed);
            });
            let cancel = || flag.load(Ordering::Relaxed);
            let res = draw_with(&slow, NONE, &data("shapes.svg"), &Limits::default(), &cancel);
            assert!(matches!(res, Err(ToolError::Cancelled)), "{res:?}");
        });
        assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
    }
}
