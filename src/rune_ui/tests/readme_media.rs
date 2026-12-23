//! The README's pictures (`docs/images/readme`), drawn from the fixture
//! scenes in a dark and a light window: `scripts/readme-media.sh` runs these
//! ignored tests. Run it again when the window's look changes.
//!
//! `HEX_README_MEDIA` names the folder they go to. Every picture is piped to
//! ffmpeg, a clip frame by frame with a ring where the pointer is.

use std::io::Write;
use std::process::{Child, Command, Stdio};

use super::*;

/// The clips' frame rate, and the runtime frames drawn for each of theirs.
const FPS: usize = 12;
const STEPS: usize = 60 / FPS;
const CLIP_WIDTH: u32 = 960;
const STILL_WIDTH: u32 = 1400;
/// How long the old Notes part of `quick-add` runs before Vocabulary opens.
const NOTES_SECONDS: &str = "6.6";

fn folder() -> std::path::PathBuf {
    let folder = std::env::var_os("HEX_README_MEDIA").expect("HEX_README_MEDIA names the folder");
    std::fs::create_dir_all(&folder).unwrap();
    folder.into()
}

fn output(name: &str, dark: bool, kind: &str) -> std::path::PathBuf {
    let theme = if dark { "dark" } else { "light" };
    folder().join(format!("{name}-{theme}.{kind}"))
}

/// ffmpeg reading RGBA frames of `size` pixels.
fn ffmpeg(size: (u32, u32), before: &[&str], after: &[&str], to: &std::path::Path) -> Child {
    Command::new("ffmpeg")
        .args(["-v", "error", "-y"])
        .args(before)
        .args(["-f", "rawvideo", "-pix_fmt", "rgba", "-s"])
        .arg(format!("{}x{}", size.0, size.1))
        .args(["-r", &FPS.to_string(), "-i", "-"])
        .args(after)
        .arg(to)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg draws the README's pictures")
}

/// `state` in the window, or with a `heading` only the pane's part from
/// there down, `height` tall, of a window tall enough to hold it.
fn still(name: &str, state: fn() -> Ui, part: Option<(&str, f32)>) {
    let _stable = crate::dev_build::pretend_stable();
    for dark in [true, false] {
        crate::desktop::i18n::apply(Some("en"));
        let size = if part.is_some() {
            GOLDEN_SIZE
        } else {
            PANE_SIZE
        };
        let mut rt = runtime_for(state(), dark, size);
        settle(&mut rt);
        let crop = part.map_or_else(String::new, |(heading, height)| {
            let at = rt
                .elements()
                .into_iter()
                .find(|e| e.text.as_deref() == Some(heading))
                .unwrap_or_else(|| panic!("no {heading}"))
                .rect;
            let [left, top] = [at[0] - 16.0, at[1] - 14.0].map(|v| v * GOLDEN_SCALE);
            let right = 12.0 * GOLDEN_SCALE;
            format!(
                "crop=iw-{left}-{right}:{}:{left}:{top},",
                height * GOLDEN_SCALE
            )
        });
        let (width, height, pixels) = render_runtime(rt, size).expect("a GPU to draw with");
        let filter = format!("{crop}scale={STILL_WIDTH}:-2:flags=lanczos");
        let to = output(name, dark, "png");
        let after = ["-vf", &filter, "-frames:v", "1"];
        let mut child = ffmpeg((width, height), &[], &after, &to);
        child.stdin.take().unwrap().write_all(&pixels).unwrap();
        assert!(child.wait().unwrap().success());
    }
}

fn scene(name: &str) -> Ui {
    let mut state = Ui::with(AppSettings::default(), Service::Fixture(Vec::new()));
    let (_, apply) = SCENES.iter().find(|(scene, _)| *scene == name).unwrap();
    apply(&mut state);
    // As an install has them: the features VibeHex starts with, and no Voice
    // Filter, which only a developer build offers.
    for feature in crate::labs::Feature::ALL {
        if feature.vibehex_base() {
            feature.set(&mut state.settings, true);
        }
    }
    state.settings.experimental.hex_microphone = false;
    state.platform.hex_microphone = None;
    state
}

struct Clip {
    rt: Runtime<Ui>,
    gpu: std::sync::MutexGuard<'static, Gpu>,
    renderer: rune::render::Renderer,
    target: rune::render::Offscreen,
    ffmpeg: Child,
    at: (f32, f32),
    pressed: bool,
    /// Where the meeting's recording is playing, moved on by every frame.
    playing_ms: Option<u64>,
}

impl Clip {
    /// `notes` leads with the Notes part of that clip as it is now.
    fn new(name: &str, state: Ui, dark: bool, notes: Option<&std::path::Path>) -> Self {
        let size = PANE_SIZE;
        let rt = runtime_for(state, dark, size);
        let gpu = gpu().expect("a GPU to draw with");
        let pixels = (
            (size.0 * GOLDEN_SCALE) as u32,
            (size.1 * GOLDEN_SCALE) as u32,
        );
        let scale = format!("scale={CLIP_WIDTH}:744:flags=lanczos,setsar=1");
        let palette = "split[a][b];[a]palettegen=stats_mode=full[p];[b][p]paletteuse=dither=none:diff_mode=rectangle";
        let (before, filter) = match notes {
            Some(notes) => (
                vec!["-t", NOTES_SECONDS, "-i", notes.to_str().unwrap()],
                format!(
                    "[0:v]fps={FPS},{scale},format=rgba[old];[1:v]{scale},format=rgba[new];[old][new]concat=n=2,{palette}"
                ),
            ),
            None => (Vec::new(), format!("[0:v]{scale},{palette}")),
        };
        let ffmpeg = ffmpeg(
            pixels,
            &before,
            &["-filter_complex", &filter, "-loop", "0"],
            &output(name, dark, "gif"),
        );
        Self {
            renderer: crate::rune_ui::offscreen::renderer(&gpu.device),
            target: crate::rune_ui::offscreen::target(&gpu.device, pixels.0, pixels.1),
            rt,
            gpu,
            ffmpeg,
            at: (size.0 * 0.6, size.1 * 0.62),
            pressed: false,
            playing_ms: None,
        }
    }

    fn frame(&mut self) {
        if let Some(at_ms) = &mut self.playing_ms {
            let of = playback::Of::Meeting("preview-notes".into());
            let still = playback::Playback::still(of, *at_ms, 1_640_000, true, true);
            self.rt.update(|ui, _| ui.playback = still);
            *at_ms += 1_000 / FPS as u64;
        }
        for _ in 0..STEPS {
            self.rt.frame(1.0 / 60.0);
        }
        let mut pixels = draw_window(&self.gpu, &mut self.renderer, &self.target, &mut self.rt);
        self.ring(&mut pixels);
        self.ffmpeg
            .stdin
            .as_mut()
            .unwrap()
            .write_all(&pixels)
            .unwrap();
    }

    /// The pointer: a ring, smaller and filled while it presses.
    fn ring(&self, pixels: &mut [u8]) {
        let (width, height) = (self.target.width as i32, self.target.height as i32);
        let (x, y) = (self.at.0 * GOLDEN_SCALE, self.at.1 * GOLDEN_SCALE);
        let radius = if self.pressed { 20.0 } else { 26.0 };
        let reach = radius as i32 + 4;
        for py in (y as i32 - reach).max(0)..(y as i32 + reach).min(height) {
            for px in (x as i32 - reach).max(0)..(x as i32 + reach).min(width) {
                let far = ((px as f32 - x).powi(2) + (py as f32 - y).powi(2)).sqrt();
                let edge = (2.5 - (far - radius).abs()).clamp(0.0, 1.0);
                let inside = (radius - far).clamp(0.0, 1.0) * if self.pressed { 0.5 } else { 0.22 };
                let at = ((py * width + px) * 4) as usize;
                for (value, over) in [(128.0, inside), (235.0, edge * 0.95)] {
                    for channel in &mut pixels[at..at + 3] {
                        *channel = (f32::from(*channel) * (1.0 - over) + value * over) as u8;
                    }
                }
                // A dark hairline outside keeps the ring visible on white.
                let rim = (1.5 - (far - radius - 3.0).abs()).clamp(0.0, 1.0) * 0.55;
                for channel in &mut pixels[at..at + 3] {
                    *channel = (f32::from(*channel) * (1.0 - rim) + 60.0 * rim) as u8;
                }
            }
        }
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds * FPS as f32).round() as usize {
            self.frame();
        }
    }

    fn move_to(&mut self, to: (f32, f32)) {
        let from = self.at;
        let far = ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
        let frames = (far / 90.0).clamp(3.0, 7.0) as usize;
        for step in 1..=frames {
            let t = step as f32 / frames as f32;
            let t = t * t * (3.0 - 2.0 * t);
            self.at = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            self.rt.pointer_move(self.at.0, self.at.1);
            self.frame();
        }
    }

    fn press(&mut self, to: (f32, f32)) {
        self.move_to(to);
        self.frame();
        self.pressed = true;
        self.rt.pointer_down(to.0, to.1);
        self.frame();
        self.rt.pointer_up(to.0, to.1);
        self.frame();
        self.pressed = false;
        self.frame();
    }

    fn press_key(&mut self, key: &str) {
        let to = self.rt.find(key).unwrap_or_else(|| panic!("no {key}"));
        self.press(to);
    }

    /// Where `text` is drawn: its last place, the newest turn's in a
    /// conversation, or with `text#n` the one `n` before that.
    fn place(&self, text: &str) -> Option<(f32, f32)> {
        let (text, before) = text.split_once('#').unwrap_or((text, "0"));
        self.rt
            .elements()
            .into_iter()
            .rev()
            .filter(|e| !e.exiting && e.text.as_deref() == Some(text))
            .nth(before.parse().unwrap())
            .map(|e| (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0))
    }

    /// Wheels until `text` is well inside the pane, then presses it.
    fn press_text(&mut self, text: &str) {
        self.reveal(text);
        // The last press can still be moving the layout.
        self.wait(0.4);
        self.move_to(self.place(text).unwrap());
        let to = self.place(text).unwrap();
        self.press(to);
    }

    fn reveal(&mut self, text: &str) {
        for _ in 0..80 {
            let Some((_, y)) = self.place(text) else {
                panic!("no {text:?} among {:#?}", texts(&self.rt));
            };
            let by = if y > PANE_SIZE.1 - 175.0 {
                -45.0
            } else if y < 95.0 {
                45.0
            } else {
                return;
            };
            self.rt.wheel(600.0, 380.0, by);
            self.frame();
            if self
                .place(text)
                .is_some_and(|(_, after)| (after - y).abs() < 0.5)
            {
                return;
            }
        }
    }

    fn save(mut self) {
        drop(self.ffmpeg.stdin.take());
        assert!(self.ffmpeg.wait().unwrap().success());
    }
}

fn clip(name: &str, state: fn() -> Ui, play: fn(&mut Clip)) {
    let _stable = crate::dev_build::pretend_stable();
    for dark in [true, false] {
        crate::desktop::i18n::apply(Some("en"));
        let mut clip = Clip::new(name, state(), dark, None);
        play(&mut clip);
        clip.save();
    }
}

#[test]
#[ignore = "draws the README's pictures; run scripts/readme-media.sh"]
fn assistant_setup() {
    clip(
        "assistant-setup",
        || {
            let mut ui = scene("assistant-start");
            ui.meetings.meetings.clear();
            ui.history.entries.clear();
            ui
        },
        |clip| {
            clip.wait(1.0);
            clip.press_text("Set VibeHex up for me");
            clip.wait(1.0);
            for chip in [
                "Dictation into code and the terminal",
                // Dictation's cleanup, then the notes'.
                "Codex#1",
                "Codex",
                "Continue",
            ] {
                clip.press_text(chip);
            }
            clip.wait(0.8);
            for answer in ["No#3", "Yes, turn it on#2", "Yes, turn it on#1", "Continue"] {
                clip.press_text(answer);
            }
            clip.wait(0.8);
            clip.press_text("Skip to the plan");
            clip.wait(1.4);
            // The tick on its row.
            let (_, y) = clip.place("Spoken symbols").unwrap();
            let ticks = clip.rt.elements().into_iter();
            let tick = ticks
                .filter(|e| !e.exiting && e.key.as_deref() == Some("check"))
                .map(|e| e.rect)
                .find(|rect| (rect[1]..rect[1] + rect[3]).contains(&y))
                .expect("the row's tick");
            clip.press((tick[0] + tick[2] / 2.0, tick[1] + tick[3] / 2.0));
            clip.wait(0.8);
            let apply = clip
                .rt
                .elements()
                .into_iter()
                .rev()
                .filter(|e| !e.exiting)
                .find_map(|e| e.text.filter(|text| text.starts_with("Apply ")))
                .expect("Apply");
            clip.press_text(&apply);
            clip.wait(2.4);
        },
    );
}

#[test]
#[ignore = "draws the README's pictures; run scripts/readme-media.sh"]
fn assistant_answer() {
    clip(
        "assistant-answer",
        || {
            let mut ui = scene("assistant-start");
            crate::rune_ui::assistant::fixture::promised(&mut ui);
            ui
        },
        |clip| {
            clip.wait(1.6);
            clip.press_text("1");
            clip.wait(2.8);
            clip.press_text("Back to Assistant");
            clip.wait(1.2);
        },
    );
}

#[test]
#[ignore = "draws the README's pictures; run scripts/readme-media.sh"]
fn meetings_follow() {
    clip(
        "meetings-follow",
        || scene("meetings-playback"),
        |clip| {
            clip.playing_ms = Some(9_000);
            clip.wait(1.6);
            for (line, at_ms, seconds) in [
                (
                    "If we're seeing Roblox, the idea should be to become Roblox.",
                    24_000,
                    3.0,
                ),
                ("Prototype it in WebGPU, whatever's faster.", 40_000, 2.0),
                (
                    "The build screen looks rough, by the way. We need a proposal for it.",
                    95_000,
                    3.4,
                ),
            ] {
                clip.press_text(line);
                clip.playing_ms = Some(at_ms);
                clip.wait(seconds);
            }
        },
    );
}

#[test]
#[ignore = "draws the README's pictures; run scripts/readme-media.sh"]
fn quick_add() {
    let old = std::env::var("HEX_README_NOTES").expect("the folder with the clip's Notes part");
    let _stable = crate::dev_build::pretend_stable();
    for dark in [true, false] {
        let mut ui = scene("mac-settings");
        ui.settings.vocabulary = Vec::new();
        for (term, heard) in [
            ("GitHub", "git hub"),
            ("Kubernetes", "cube or netties, cooper netties"),
            ("MCP", "m c p, em see pee"),
            ("PostgreSQL", "postgres q l, post gress"),
            ("OpenCode", "open code"),
            ("Claude Code", "cloud code"),
        ] {
            let heard = crate::dictation::vocabulary::parse_sounds_like(heard);
            crate::dictation::vocabulary::add(&mut ui.settings.vocabulary, term, &heard).unwrap();
        }
        ui.vocabulary = vocabulary::VocabularyEditor::new(&ui.settings.vocabulary);
        vocabulary::open(&mut ui);
        let theme = if dark { "dark" } else { "light" };
        let notes = std::path::Path::new(&old).join(format!("quick-add-{theme}.gif"));
        let mut clip = Clip::new("quick-add", ui, dark, Some(&notes));
        clip.at = (-100.0, -100.0);
        // The caret in the new term, without a pointer on screen.
        settle(&mut clip.rt);
        let (x, y) = clip.place("Claude Code").expect("the new term's row");
        clip.rt.pointer_down(x, y);
        clip.rt.pointer_up(x, y);
        clip.wait(3.0);
        clip.save();
    }
}

#[test]
#[ignore = "draws the README's pictures; run scripts/readme-media.sh"]
fn sidebar_fold() {
    clip(
        "sidebar-fold",
        || {
            let mut ui = scene("sidebar-foldable");
            ui.sidebar_tip = None;
            ui
        },
        |clip| {
            clip.wait(0.8);
            clip.press_key("sidebar-close");
            clip.wait(0.8);
            clip.press_key("nav-meetings");
            clip.wait(1.2);
            clip.press_key("sidebar-open");
            clip.wait(1.4);
        },
    );
}

#[test]
#[ignore = "draws the README's pictures; run scripts/readme-media.sh"]
fn stills() {
    let cleanup = Some(("AI cleanup", 440.0));
    still("settings", || scene("mac-settings"), None);
    still("search", || scene("mac-sidebar-search"), None);
    still(
        "cleanup-built-in",
        || scene("output-ai-cleanup-local"),
        cleanup,
    );
    still(
        "cleanup-codex",
        || scene("output-ai-cleanup-codex"),
        cleanup,
    );
    still("files", || scene("files-playback"), None);
    still("meetings-requests", || scene("meetings-requests"), None);
    still(
        "vocabulary",
        || scene("mac-settings-vocabulary-text-en"),
        None,
    );
    still("labs", || scene("mac-labs"), None);
}
