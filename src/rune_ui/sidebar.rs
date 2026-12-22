//! The sidebar: VibeHex's logo and Close sidebar, Search, every pane in
//! navigation order, Labs, and About; at the bottom an update to take,
//! Assistant with What's new at its row's end, and Quit on Linux. It folds
//! into a column of icons ([`fold`]). The version and the update check are
//! About's (`about::update`), so Hex's footer is gone.

use rune_kit::{ControlSize, IconButton, IconButtonVariant};

pub(super) mod fold;
pub(super) use fold::folded;

use super::*;

static SETTINGS_ICON: Icon = Icon {
    name: "hex-settings",
    view: 24.0,
    body: include_str!("../../assets/icons/settings.svg"),
};
static MODES_ICON: Icon = Icon {
    name: "hex-modes",
    view: 24.0,
    body: include_str!("../../assets/icons/modes.svg"),
};
static OUTPUT_ICON: Icon = Icon {
    name: "hex-output",
    view: 24.0,
    body: include_str!("../../assets/icons/output.svg"),
};
static HISTORY_ICON: Icon = Icon {
    name: "hex-history",
    view: 24.0,
    body: include_str!("../../assets/icons/history.svg"),
};
static ACTIVITY_ICON: Icon = Icon {
    name: "hex-activity",
    view: 24.0,
    body: include_str!("../../assets/icons/activity.svg"),
};
static HUD_LAB_ICON: Icon = Icon {
    name: "hex-hud-lab",
    view: 24.0,
    body: include_str!("../../assets/icons/hud-lab.svg"),
};
pub(super) static VOICE_FILTER_ICON: Icon = Icon {
    name: "hex-voice-filter",
    view: 24.0,
    body: include_str!("../../assets/icons/voice-filter.svg"),
};
static MEETINGS_ICON: Icon = Icon {
    name: "hex-meetings",
    view: 24.0,
    body: include_str!("../../assets/icons/meetings.svg"),
};
/// A page with a sound wave on it.
static FILES_ICON: Icon = Icon {
    name: "hex-files",
    view: 16.0,
    body: r#"<path d="M4 1.8h5l3.5 3.5v8.9H4z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/><path d="M9 1.8v3.5h3.5M6.5 9v3M8.3 8v5M10.1 9.5v2" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
/// A window with its sidebar edge: Close sidebar, and Labs' row.
pub(super) static CLOSE_SIDEBAR_ICON: Icon = Icon {
    name: "hex-close-sidebar",
    view: 16.0,
    body: r#"<rect x="2" y="2.5" width="12" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M6 2.5v11" fill="none" stroke="currentColor" stroke-width="1.3"/>"#,
};
/// The same window with a chevron pointing out of its sidebar.
static OPEN_SIDEBAR_ICON: Icon = Icon {
    name: "hex-open-sidebar",
    view: 16.0,
    body: r#"<rect x="2" y="2.5" width="12" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M6 2.5v11M8.5 6.5 10 8l-1.5 1.5" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
/// A folded newspaper: What's new, at the end of Assistant's row.
static NEWS_ICON: Icon = Icon {
    name: "hex-news",
    view: 16.0,
    body: r#"<path d="M2.2 3h9v9.2a1.3 1.3 0 0 0 1.3 1.3H3.5a1.3 1.3 0 0 1-1.3-1.3zM11.2 6.2h2.6v6a1.3 1.3 0 0 1-2.6 0M4.4 5.4h4.6v2.4H4.4zM4.4 10.3H9" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
#[cfg(hex_capture)]
pub(super) static SCRAWL_ICON: Icon = Icon {
    name: "hex-scrawl",
    view: 24.0,
    body: include_str!("../../assets/icons/scrawl.svg"),
};

/// Every pane, in navigation order. Which ones show depends on the OS's
/// [`platform::Capabilities`] and opt-ins ([`Pane::shown`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Pane {
    /// Dictation, output, and application basics.
    #[default]
    General,
    /// Read-only reference for the current settings and platform.
    Shortcuts,
    /// What Hex does to every dictation and in some apps, read-only: the
    /// person's agent edits it.
    Output,
    /// The old per-app editor, in the sidebar while Labs › Modes editor is on
    /// (the `--snap` scenes render it directly).
    Modes,
    /// Recorded calls and their settings, or the setup screen while off.
    Meetings,
    /// Audio and video files transcribed and reworked (macOS).
    Files,
    History,
    /// Unified Capture: screenshots, recording, and Annotate, with its
    /// captures list and settings switched in the header.
    #[cfg(hex_capture)]
    Capture,
    /// The Hex Microphone's driver, tuning, and try-it demo (macOS, while
    /// its Labs toggle is on).
    VoiceFilter,
    /// The dictation indicator's tuning scene (dev scene only).
    HudLab,
    /// Legacy event-log inspector scene (scene only).
    Activity,
    /// VibeHex, its source, and its developer: after Labs.
    About,
    /// Questions about VibeHex, answered from its guide: at the bottom,
    /// apart from the navigation (on by default, not in Labs).
    Assistant,
    /// What came in each VibeHex release (`whats_new`): the newspaper at the
    /// end of Assistant's row.
    WhatsNew,
}

/// The open pane's actions for its title bar, and its body.
/// Assistant's place probe draws the panes without a frame, so `cx` is
/// optional.
pub(super) fn body(
    ui: &Ui,
    p: Paint,
    reduced: bool,
    cx: Option<&Cx<Ui>>,
    layer: &mut Vec<El>,
) -> (Vec<El>, El) {
    match ui.pane {
        _ if ui.labs_open => (
            vec![labs::search_field(ui, p)],
            labs::page(ui, p, cx, layer),
        ),
        Pane::General => (Vec::new(), general::pane(ui, p, layer)),
        Pane::Shortcuts => shortcuts::pane(ui, p),
        Pane::Output => (Vec::new(), output::pane(ui, p, reduced, layer)),
        Pane::Modes => modes::pane(ui, p, layer),
        Pane::History => history::pane(ui, p, layer),
        Pane::Meetings => meetings::pane(ui, p, layer),
        Pane::Files => files::pane(ui, p, layer),
        #[cfg(hex_capture)]
        Pane::Capture => (capture::header_actions(ui, p), capture::pane(ui, p, layer)),
        Pane::VoiceFilter => (Vec::new(), fun::pane(ui, p)),
        Pane::HudLab => hud_lab::pane(ui, p),
        Pane::Activity => activity::pane(ui, p),
        Pane::About => (Vec::new(), about::pane(ui, p)),
        Pane::Assistant => assistant::pane(ui, p, reduced, layer),
        Pane::WhatsNew => (Vec::new(), super::whats_new::feed(ui, p)),
    }
}

impl Pane {
    #[cfg(test)]
    pub(super) const ALL: &[Pane] = &[
        Pane::General,
        Pane::Shortcuts,
        Pane::Output,
        Pane::Modes,
        Pane::Meetings,
        Pane::Files,
        Pane::History,
        #[cfg(hex_capture)]
        Pane::Capture,
        Pane::VoiceFilter,
        Pane::HudLab,
        Pane::Activity,
        Pane::About,
        Pane::Assistant,
    ];

    pub(super) fn shown(self, ui: &Ui) -> bool {
        let caps = ui.platform.caps;
        match self {
            Pane::Shortcuts => shortcuts::available(ui),
            Pane::HudLab | Pane::Activity => false,
            // Labs › Modes editor; scenes render the pane without the lab.
            Pane::Modes => ui.settings.labs.modes_editor,
            // An ordinary item on every OS even while off: the pane itself
            // offers to turn it on. Hidden only when an organization locks it.
            Pane::Meetings => {
                caps.meetings
                    && !crate::policy::Policy::current().locks(crate::policy::Lock::Meetings)
            }
            Pane::Files => files::available(ui),
            // On from Labs (dev builds), or while its driver is installed.
            Pane::VoiceFilter => caps.fun && fun::running(ui),
            #[cfg(hex_capture)]
            // VibeHex: Capture is off by default, and its pane comes with it
            // (a Labs card turns it on).
            Pane::Capture => ui.platform.scrawl.is_some() && capture::has_list(ui),
            Pane::Assistant => ui.settings.assistant.enabled,
            _ => true,
        }
    }

    pub(super) fn header_title(self, ui: &Ui) -> &'static str {
        let _ = ui;
        self.title()
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Pane::General => tr("General"),
            Pane::Shortcuts => tr("Shortcuts"),
            Pane::Output => tr("Output"),
            Pane::Modes => tr("Modes"),
            Pane::History => tr("History"),
            Pane::Meetings => tr("Meetings"),
            Pane::Files => tr("Files"),
            #[cfg(hex_capture)]
            Pane::Capture => tr("Capture"),
            Pane::VoiceFilter => tr("Voice Filter"),
            Pane::HudLab => "HUD Lab",
            Pane::Activity => tr("Activity"),
            Pane::About => tr("About"),
            Pane::Assistant => tr("Assistant"),
            Pane::WhatsNew => tr("What's new"),
        }
    }

    /// The title's English source, which settings search matches in every
    /// interface language.
    pub(super) fn english(self) -> &'static str {
        match self {
            Pane::General => "General",
            Pane::Shortcuts => "Shortcuts",
            Pane::Output => "Output",
            Pane::Modes => "Modes",
            Pane::History => "History",
            Pane::Meetings => "Meetings",
            Pane::Files => "Files",
            #[cfg(hex_capture)]
            Pane::Capture => "Capture",
            Pane::VoiceFilter => "Voice Filter",
            Pane::HudLab => "HUD Lab",
            Pane::Activity => "Activity",
            Pane::About => "About",
            Pane::Assistant => "Assistant",
            Pane::WhatsNew => "What's new",
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Pane::General => "nav-general",
            Pane::Shortcuts => "nav-shortcuts",
            Pane::Output => "nav-output",
            Pane::Modes => "nav-modes",
            Pane::History => "nav-history",
            Pane::Meetings => "nav-meetings",
            Pane::Files => "nav-files",
            #[cfg(hex_capture)]
            Pane::Capture => "nav-capture",
            Pane::VoiceFilter => "nav-voice-filter",
            Pane::HudLab => "nav-hud-lab",
            Pane::Activity => "nav-activity",
            Pane::About => "nav-about",
            Pane::Assistant => "nav-assistant",
            Pane::WhatsNew => "nav-whats-new",
        }
    }

    pub(super) fn icon(self) -> &'static Icon {
        match self {
            Pane::General => &SETTINGS_ICON,
            Pane::Shortcuts => &icons::KEYBOARD,
            Pane::Output => &OUTPUT_ICON,
            Pane::Modes => &MODES_ICON,
            Pane::History => &HISTORY_ICON,
            Pane::Meetings => &MEETINGS_ICON,
            Pane::Files => &FILES_ICON,
            #[cfg(hex_capture)]
            Pane::Capture => &icons::CAMERA,
            Pane::VoiceFilter => &VOICE_FILTER_ICON,
            Pane::HudLab => &HUD_LAB_ICON,
            Pane::Activity => &ACTIVITY_ICON,
            Pane::About => &icons::INFO,
            Pane::Assistant => &assistant::face::FACE,
            Pane::WhatsNew => &NEWS_ICON,
        }
    }
}

/// macOS draws the traffic lights over the sidebar (Rune's window has a
/// transparent, full-size title bar), so the navigation starts below them.
const SIDEBAR_TOP: f32 = if cfg!(target_os = "macos") {
    40.0
} else {
    20.0
};

/// Where the close button's top-left sits, in points from the window's
/// top-left (macOS). AppKit's own (9, 9) crowds the window's corner.
pub(super) const TRAFFIC_LIGHTS: (f32, f32) = (14.0, 14.0);

/// Where the zoom button, the last of the three, ends: in points from the
/// window's left edge (macOS). Anything at the top left starts after it.
pub(super) const TRAFFIC_LIGHTS_END: f32 =
    TRAFFIC_LIGHTS.0 + 2.0 * rune::Chrome::TRAFFIC_PITCH + rune::Chrome::TRAFFIC_LIGHT;

/// From the sidebar edge to a row, and again from the row to its contents.
pub(super) const SIDEBAR_PAD: f32 = 8.0;

/// On macOS the sidebar and the pane header stand in for the title bar the
/// window draws none of: pressing their background moves the window.
pub(super) fn title_bar(element: El) -> El {
    if cfg!(target_os = "macos") {
        element.window_drag()
    } else {
        element
    }
}

/// The title bar of the content panel: an optional back button, the title, a
/// view switch that stays beside it, and the pane's actions on the right,
/// between the edges the cards and fields under it share. The title is the
/// pane's level 1 heading.
pub(super) fn pane_header(
    p: Paint,
    title: &str,
    back: Option<El>,
    switch: Option<El>,
    actions: Vec<El>,
) -> El {
    let (h, top) = (METRICS.header_h - 8.0, 8.0);
    let title_el = text(title)
        .key("pane-title")
        .role("heading")
        .level(1)
        .font(tune!(p, view_font, view_type, controls::VIEW_TITLE))
        .color(tune!(p, view_ink, heading_color, p.text()))
        .shrink()
        .truncate();
    let heading = match back {
        Some(back) => row()
            .key("header-heading")
            // VibeHex: Back to Assistant is a box of its own beside the title.
            .gap(12.0)
            .center_y()
            .shrink()
            .min_w(0.0)
            .child(back)
            .child(title_el),
        None => title_el,
    };
    let panel_w = if p.viewport.0 > 0.0 {
        p.viewport.0 - sidebar_width(p) - 8.0
    } else {
        f32::INFINITY
    };
    if panel_w < 540.0 && switch.is_some() && !actions.is_empty() {
        let header_gap: f32 = tune!(p, header_gap, 16.0);
        let leading = row()
            .key("header-leading")
            .gap(header_gap.min(12.0))
            .center_y()
            .shrink()
            .min_w(0.0)
            .child(heading)
            .children(switch);
        let trailing = row()
            .key("header-actions")
            .gap(8.0)
            .center_y()
            .flex_wrap()
            .children(actions);
        return title_bar(row())
            .key("pane-header")
            .min_h(tune!(p, header_h, h))
            .py(10.0)
            .px(controls::page_edge(p))
            .gap(8.0)
            .flex_wrap()
            .justify_between()
            .center_y()
            .child(leading)
            .child(trailing);
    }
    title_bar(row())
        .key("pane-header")
        .h(tune!(p, header_h, h))
        .pt(tune!(p, header_top, top))
        .px(controls::page_edge(p))
        .gap(8.0)
        .center_y()
        .child(heading)
        .children(switch.map(|switch| switch.ml(tune!(p, header_gap, 16.0) - 8.0)))
        .child(el().key("header-spacer").grow(1.0))
        .children(actions)
}

/// A quiet back button for a pane opened from a list inside it.
#[allow(dead_code)] // Used by Meetings M1 in PR 4
pub(super) fn back_button(
    p: Paint,
    label: &str,
    on_press: impl Fn(&mut Ui, &mut Tx) + 'static,
) -> El {
    IconButton::new(&rune_theme_opencode::icons::CHEVRON_LEFT)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Regular)
        .label(label)
        .help(label)
        .on_press(on_press)
        .build(p.k)
        .key("pane-back")
}

/// The sidebar's width for the current viewport: full width at normal and
/// 1.5× sizes, trimmed slightly only when zoomed ~2× in an unresized window
/// so the main panel keeps breathing room.
///
/// VibeHex: folded into icons, the rail's ([`Paint::rail`]).
pub(super) fn sidebar_width(p: Paint) -> f32 {
    if p.rail {
        return fold::WIDTH;
    }
    let base = sidebar_v2::WIDTH;
    if p.viewport.0 > 0.0 && p.viewport.0 < 520.0 {
        base.min(176.0)
    } else {
        base
    }
}

/// VibeHex: from the last thing at the bottom to the window's edge.
pub(super) const BOTTOM: f32 = 12.0;

/// `still`: Reduce Motion is on, so Assistant's face holds still.
pub(super) fn sidebar(ui: &Ui, p: Paint, still: bool, cx: &Cx<Ui>, layer: &mut Vec<El>) -> El {
    if p.rail {
        return fold::rail(ui, p, still, layer);
    }
    let labs_slot = nav_slot(
        p,
        "nav-labs",
        &labs::LABS_ICON,
        tr("Labs"),
        ui.labs_open,
        |ui, tx| {
            if !ui.labs_open {
                labs::open(ui, tx);
            }
        },
    );
    let nav = lists::source_list(col().key("nav"))
        .children(
            labs::main_panes(ui)
                .into_iter()
                .map(|pane| pane_slot(ui, p, pane)),
        )
        .child(labs_slot)
        .child(pane_slot(ui, p, Pane::About));
    let width = sidebar_width(p);
    let edge = tune!(p, sidebar_pad, sidebar_v2::EDGE);
    title_bar(col())
        .key("sidebar")
        .role("navigation")
        .w(tune!(p, sidebar_w, width))
        .h_full()
        .pt(SIDEBAR_TOP)
        .pb(BOTTOM)
        .px(edge)
        .child(
            row()
                .key("brand-row")
                .mb(sidebar_v2::LABEL_GAP)
                .center_y()
                .child(super::brand::header(p).grow(1.0).shrink())
                .children(fold::foldable(ui).then(|| fold::close_button(ui, p, layer))),
        )
        .child(
            find_popover::trigger(ui, p).mb(if find_popover::sidebar::active(ui) {
                find_popover::sidebar::RESULTS_GAP
            } else {
                tune!(p, search_gap, sidebar_v2::SEARCH_GAP)
            }),
        )
        .child(if find_popover::sidebar::active(ui) {
            find_popover::sidebar::results(ui, p)
        } else {
            col()
                .key("nav-scroll")
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .clip_soft(0.0)
                .scroll(ScrollSpec::default())
                .child(nav)
        })
        .children(sidebar_update::group(ui, p, cx))
        .child(bottom_row(ui, p, still, layer))
        .children(host::QUIT_IN_WINDOW.then(|| quit_item(p)))
}

/// Assistant, with What's new's newspaper at the row's right end; What's
/// new alone, as an ordinary item, while Assistant is off.
fn bottom_row(ui: &Ui, p: Paint, still: bool, layer: &mut Vec<El>) -> El {
    let row = row().key("bottom-row").mt(sidebar_v2::INSET).center_y();
    match super::assistant::nav::item(ui, p, still) {
        Some(item) => row
            .child(item.grow(1.0).shrink().min_w(0.0))
            .child(fold::news_button(ui, p, rune_kit::Placement::Top, layer)),
        None => row.child(pane_slot(ui, p, Pane::WhatsNew).grow(1.0)),
    }
}

fn pane_slot(ui: &Ui, p: Paint, pane: Pane) -> El {
    nav_slot(
        p,
        pane.key(),
        pane.icon(),
        pane.title(),
        ui.pane == pane && !ui.labs_open,
        move |ui, tx| ui.select_pane(pane, tx),
    )
}

/// Linux has no tray: the window's way to stop VibeHex. Closing the window
/// keeps it dictating.
fn quit_item(p: Paint) -> El {
    let c = &p.k.c;
    row()
        .key("quit")
        .role("button")
        .label(tr("Quit VibeHex"))
        .h(sidebar_v2::ITEM_H)
        .px(sidebar_v2::INSET)
        .center_y()
        .radius(sidebar_v2::RADIUS)
        .hover(c.hover)
        .press(c.pressed)
        .on_press(|ui: &mut Ui| ui.quit())
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
        .child(
            text(tr("Quit VibeHex"))
                .key("label")
                .font(p.k.ty.small)
                .color(c.text_muted)
                .truncate()
                .a11y_hidden(),
        )
}

/// A sidebar item inside its slot. Slots tile the item column, each
/// reaching halfway into the gaps around its item, so wherever the pointer
/// is in the column, the nearest item shows its hover, and a press there
/// selects it.
fn nav_slot(
    p: Paint,
    key: &'static str,
    glyph: &'static Icon,
    title: &'static str,
    on: bool,
    press: impl Fn(&mut Ui, &mut Tx) + Copy + 'static,
) -> El {
    let c = &p.k.c;
    let radius = tune!(p, nav_radius, corner, sidebar_v2::RADIUS);
    let lead = sidebar_v2::tile(p, key, glyph).key("icon");
    let mut item = row()
        .key(key)
        .role("listitem")
        .label(title)
        // The selected pane stays the first tab stop, then Search.
        .tab_index(1)
        .h(tune!(p, nav_h, sidebar_v2::ITEM_H))
        .px(tune!(p, nav_pad, sidebar_v2::INSET))
        .gap(tune!(p, nav_gap, sidebar_v2::LABEL_GAP))
        .center_y()
        .radius(radius)
        .press(c.pressed)
        .press_on_down()
        .on_press(press)
        .child(
            el().key("hover")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(radius)
                .fill(c.hover)
                .group_opacity(0.0, 1.0)
                .a11y_hidden(),
        )
        .child(lead)
        .child(
            text(title)
                .key("label")
                .font(p.row_title())
                .color(p.text())
                .shrink()
                .truncate()
                .a11y_hidden(),
        );
    if on {
        item = item.fill(c.pressed);
    }
    col()
        .key(format!("{key}-slot"))
        .role("none")
        .hover_group()
        .press_on_down()
        .on_press(press)
        .child(lists::source_item(item, on))
}
