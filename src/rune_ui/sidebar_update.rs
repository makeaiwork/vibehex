//! The sidebar's update, a small card above Assistant: that there is one,
//! its version as a link to what it changed, and the one button that takes
//! it. While a meeting holds the restart back, the card says why instead.
//! The folded sidebar has a button (`sidebar::fold`), and so has About
//! (`about::update`).

use super::controls::PushSize;
use super::*;

/// The card's inset, and the space between its words and its button.
const CARD_PAD: f32 = 10.0;

/// The card, while there is an update to take.
pub(super) fn group(ui: &Ui, p: Paint) -> Option<El> {
    let view = ui.view.as_ref()?;
    let status = &view.update_status;
    let offer = crate::updater::offer(status)?;
    let hold = ui.restart_hold;
    // The button is short because the title says what it is about; its
    // accessible name is the whole offer.
    let (title, button) = match status {
        DesktopUpdateStatus::ReadyToRestart => (tr("Update is ready"), tr("Restart")),
        DesktopUpdateStatus::SwitchAvailable { .. } => (offer.label.as_str(), tr("Switch")),
        _ => (tr("Update available"), tr("Download")),
    };
    let (shown, name) = match hold {
        Some(_) => (tr("Restart after meeting"), tr("Restart after meeting")),
        None => (button, offer.label.as_str()),
    };
    let action = offer.action.clone();
    // The card's one action, so it stands out in it.
    let button = rune_kit::Button::new(shown)
        .variant(match hold {
            None => rune_kit::ButtonVariant::Contrast,
            Some(_) => rune_kit::ButtonVariant::Neutral,
        })
        .disabled(hold.is_some())
        .on_press(move |ui: &mut Ui| ui.send(Request::Desktop(action.clone())))
        .build_push(p.k)
        .key("sidebar-update")
        .label(name)
        .w_full();
    let button = match hold {
        Some(hold) => button.description(hold.reason()),
        None => button,
    };
    let small = |key: &'static str, words: &str| {
        text(words)
            .key(key)
            // The most air five lines have in the smallest window.
            .font(p.k.ty.small.lh(13.0))
            .color(p.muted())
            .wrap()
    };
    // Why this copy can't update itself (Windows only) follows the title.
    let blocked = view
        .update_blocked
        .filter(|_| *status == DesktopUpdateStatus::Available)
        .map(|why| small("sidebar-update-blocked", tr(why)));
    let words = col()
        .key("words")
        .w_full()
        .gap(2.0)
        .child(
            text(title)
                .key("sidebar-update-title")
                .font(p.k.ty.ui_medium)
                .color(p.text())
                .wrap(),
        )
        .children(match hold {
            Some(hold) => Some(small("sidebar-update-reason", hold.reason()).a11y_hidden()),
            None => whats_new(ui, p),
        })
        .children(blocked);
    Some(
        super::controls::card_surface(p, "sidebar-update-group")
            .padding(CARD_PAD)
            .gap(CARD_PAD)
            .child(words)
            .child(button),
    )
}

/// What's new in the update: the update sheet once it is staged and its
/// releases are known, else the release's page.
fn whats_new(ui: &Ui, p: Paint) -> Option<El> {
    let view = ui.view.as_ref()?;
    let notes = view.update_notes.as_ref()?;
    if notes.version.is_empty() {
        return None;
    }
    let sheet =
        view.update_status == DesktopUpdateStatus::ReadyToRestart && !notes.releases.is_empty();
    let c = &p.k.c;
    let url = notes.url.clone();
    let words =
        crate::desktop::i18n::tr_named("What's new in {version}", &[("version", &notes.version)]);
    // The link is as wide as its words, and a long version truncates.
    Some(
        row().key("sidebar-update-notes-line").w_full().child(
            row()
                .key("sidebar-update-notes")
                .shrink()
                .min_w(0.0)
                .center_y()
                .radius(p.k.radius.sm)
                .role(if sheet { "button" } else { "link" })
                .label(words.clone())
                .hover(c.hover)
                .press(c.pressed)
                .focusable(true)
                .focus_ring(2.0, 0.0, c.border_focus)
                .on_press(move |ui: &mut Ui| {
                    if sheet {
                        update_sheet::open(ui);
                    } else if ui.live()
                        && let Err(error) = crate::desktop::opencode_catalog::open_url(&url)
                    {
                        ui.error = Some(format!("{error:#}"));
                    }
                })
                .child(
                    text(words)
                        .key("label")
                        .font(p.k.ty.small)
                        .color(p.muted())
                        .truncate(),
                ),
        ),
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MeetingHold {
    Recording,
    Finishing,
}

impl MeetingHold {
    pub(super) fn reason(self) -> &'static str {
        match self {
            Self::Recording => tr("VibeHex is recording a meeting. You can restart once it ends."),
            Self::Finishing => {
                tr("VibeHex is finishing the recording. You can restart when it’s done.")
            }
        }
    }
}

/// The updater's guard decides when it's safe; the recorder mirror only
/// explains why. Neither change necessarily alters the service snapshot.
pub(super) fn poll(ui: &mut Ui) -> bool {
    ui.live() && sync_hold(ui, crate::meeting::recording())
}

fn sync_hold(ui: &mut Ui, busy: bool) -> bool {
    let hold = ui.view.as_ref().and_then(|view| {
        crate::updater::offer_hold(&view.update_status, busy)?;
        Some(if crate::meeting::active::capturing() {
            MeetingHold::Recording
        } else {
            MeetingHold::Finishing
        })
    });
    if ui.restart_hold == hold {
        return false;
    }
    ui.restart_hold = hold;
    true
}

/// The update there is to take, and its button's words (About's button
/// too): upstream's one offer for every surface.
pub(super) fn action(ui: &Ui) -> Option<(String, DesktopAction)> {
    crate::updater::offer(&ui.view.as_ref()?.update_status).map(|offer| (offer.label, offer.action))
}

#[cfg(test)]
mod tests {
    use super::sidebar::SIDEBAR_PAD;
    use super::*;
    use crate::meeting::active::mirror_event;
    use crate::meeting::watcher::ControllerEvent;
    use crate::rune_ui::accessibility_tests::{node, runtime};
    use rune::a11y::Action;

    fn refresh(rt: &mut rune::Runtime<Ui>) {
        rt.invalidate();
        rt.settle_all();
        rt.frame(0.0);
    }

    fn press_update(rt: &mut rune::Runtime<Ui>, expected: DesktopAction) {
        assert!(rt.accessibility_action("sidebar-update", Action::Click, None));
        rt.frame(0.0);
        let Service::Fixture(sent) = &rt.state.service else {
            unreachable!()
        };
        assert!(matches!(sent.as_slice(), [Request::Desktop(action)] if *action == expected));
    }

    #[test]
    fn restart_waits_for_capture_and_finalization_then_needs_a_fresh_press() {
        let mut rt = runtime("mac-update-ready");
        assert!(!sync_hold(&mut rt.state, false));
        mirror_event(&ControllerEvent::RecordingStarted {
            id: "1".into(),
            title: String::new(),
            app: String::new(),
            application: None,
            automatic: false,
        });
        for expected in [MeetingHold::Recording, MeetingHold::Finishing] {
            if expected == MeetingHold::Finishing {
                mirror_event(&ControllerEvent::Stopping);
            }
            assert!(sync_hold(&mut rt.state, true));
            assert!(
                !sync_hold(&mut rt.state, true),
                "a steady hold needs no redraw"
            );
            refresh(&mut rt);
            let button = node(&rt, "sidebar-update");
            assert_eq!(button["name"], "Restart after meeting");
            assert_eq!(button["description"], expected.reason());
            let states = button["states"].as_array().unwrap();
            assert!(states.iter().any(|s| s == "disabled"));
            assert!(rt.find("sidebar-update-reason").is_some());
            assert!(rt.find("sidebar-update-notes").is_none());
            assert!(rt.find("save-error").is_none());
            assert!(!rt.accessibility_action("sidebar-update", Action::Click, None));
            let (x, y) = rt.find("sidebar-update").unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);
        }
        mirror_event(&ControllerEvent::Transcribing);
        assert!(!sync_hold(&mut rt.state, true));
        mirror_event(&ControllerEvent::Discarded("1".into()));
        assert!(
            !sync_hold(&mut rt.state, true),
            "recovery can outlast capture"
        );
        assert!(sync_hold(&mut rt.state, false));
        refresh(&mut rt);
        assert!(rt.find("sidebar-update-reason").is_none());
        assert_eq!(node(&rt, "sidebar-update")["name"], "Restart to update");
        assert!(matches!(&rt.state.service, Service::Fixture(sent) if sent.is_empty()));
        press_update(&mut rt, DesktopAction::RestartIntoUpdate);
    }

    #[test]
    fn a_meeting_does_not_block_downloads_or_hide_errors() {
        let mut rt = runtime("mac-update-recording");
        rt.state.error = Some("Settings could not be saved".into());
        rt.state.view.as_mut().unwrap().update_status = DesktopUpdateStatus::Available;
        assert!(sync_hold(&mut rt.state, true));
        refresh(&mut rt);
        assert!(rt.find("sidebar-update-reason").is_none());
        assert!(rt.find("save-error").is_some());
        press_update(&mut rt, DesktopAction::OpenUpdate);
    }

    #[test]
    fn the_held_card_leaves_the_navigation_and_assistant_their_room() {
        for scene in ["mac-update-recording", "mac-update-finishing"] {
            let mut rt = runtime(scene);
            for language in crate::desktop::i18n::LANGUAGE_CHOICES
                .iter()
                .filter_map(|(code, _)| *code)
            {
                crate::desktop::i18n::apply(Some(language));
                rt.set_viewport(MIN_WINDOW_SIZE, 2.0);
                refresh(&mut rt);
                let elements = rt.elements();
                let rect = |key: &str| {
                    elements
                        .iter()
                        .find(|e| e.key.as_deref() == Some(key))
                        .unwrap()
                        .rect
                };
                // VibeHex: About is last, and Assistant's row is at the bottom.
                let nav = rect("nav-about-slot");
                let footer = rect("sidebar-update-group");
                let bottom = rect("bottom-row");
                let reason = rect("sidebar-update-reason");
                assert!(
                    nav[1] + nav[3] <= footer[1],
                    "{scene} {language}: {nav:?} {footer:?}"
                );
                assert!(reason[1] + reason[3] <= bottom[1]);
                assert!(
                    bottom[1] + bottom[3] <= MIN_WINDOW_SIZE.1 - SIDEBAR_PAD,
                    "{scene} {language}: {bottom:?}"
                );
            }
        }
    }

    /// Only the update's card, at its actual sidebar width. Pin the
    /// text rasterizer so the same bundled font renders on every host.
    #[test]
    fn card_goldens() {
        use rune::render::Gpu;
        let Ok(gpu) = Gpu::try_new(Gpu::instance(), None) else {
            assert!(
                std::env::var_os("HEX_REQUIRE_GPU").is_none(),
                "no GPU adapter"
            );
            return;
        };
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
        let states = [
            ("ready", None, 102.0),
            ("meeting", Some(MeetingHold::Recording), 134.0),
        ];
        for (dark, (state, hold, height)) in [false, true]
            .into_iter()
            .flat_map(|dark| states.map(|state| (dark, state)))
        {
            let theme = if dark { "dark" } else { "light" };
            let name = format!("rune-update-{state}-{theme}");
            let env = rune::Env {
                system_dark: dark,
                scale: 2.0,
            };
            let size = (METRICS.sidebar_w, height);
            let mut rt = offscreen::runtime(
                scenes::staged_update(hold),
                |ui, cx| {
                    let p = Paint::window(cx.system_dark(), cx.env().scale);
                    col()
                        .fill(p.k.c.bg_deep)
                        .padding(SIDEBAR_PAD)
                        .children(group(ui, p))
                },
                size,
                env,
                rune::text::TextSystem::new(
                    rune_theme_opencode::FONTS,
                    rune_theme_opencode::FAMILIES,
                ),
            );
            rt.set_font_smoothing(rune::FontSmoothing::Windfoil);
            let (w, h) = ((size.0 * 2.0) as u32, (size.1 * 2.0) as u32);
            let pixels = offscreen::draw(&gpu, &mut rt, w, h);
            offscreen::compare_golden(&name, &folder.join(format!("{name}.png")), w, h, &pixels)
                .unwrap();
        }
    }
}
