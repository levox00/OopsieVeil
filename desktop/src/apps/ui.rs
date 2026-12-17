use super::modes::{Editor, Kind};
use super::{App, ENABLED, Edit, HIDE_ALL, Scope, State};
use rune::{
    Cursor, Cx, El, Icon, ScrollSpec, SurfaceFit, TextEdit, TextStyle, col, el, icon, row, text,
    text_input,
};

const CARD_HEIGHT: f32 = 58.;
pub(super) use veil_dummy::visual::*;

static OPTIONS: Icon = Icon {
    name: "ov-options",
    view: 24.,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M3 5h4m5 0h9M3 12h10m5 0h3M3 19h2m5 0h11"/><circle cx="9.5" cy="5" r="2.3"/><circle cx="15.5" cy="12" r="2.3"/><circle cx="7.5" cy="19" r="2.3"/></g>"#,
};
static PAUSE: Icon = Icon {
    name: "ov-pause",
    view: 24.,
    body: r#"<path d="M8 5v14m8-14v14" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round"/>"#,
};
static PLAY: Icon = Icon {
    name: "ov-play",
    view: 24.,
    body: r#"<path d="M6 4l14 8-14 8z" fill="currentColor"/>"#,
};
static MORE: Icon = Icon {
    name: "ov-more",
    view: 24.,
    body: r#"<g fill="currentColor"><circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/></g>"#,
};
static BACK: Icon = Icon {
    name: "ov-back",
    view: 24.,
    body: r#"<path d="M20 12H4m7-7-7 7 7 7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static SEARCH: Icon = Icon {
    name: "ov-search",
    view: 24.,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="2"><circle cx="10" cy="10" r="7"/><path d="m15 15 6 6" stroke-linecap="round"/></g>"#,
};
static RELOAD: Icon = Icon {
    name: "ov-refresh",
    view: 24.,
    body: r#"<path d="M20 10a8 8 0 1 0-1 7M20 4v6h-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CLEAR: Icon = Icon {
    name: "ov-clear",
    view: 24.,
    body: r#"<path d="m6 6 12 12M6 18 18 6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
};

pub(super) fn font(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).lh((size * 1.35).round())
}
pub(super) fn label(s: impl Into<String>, size: f32, weight: f32, color: u32) -> El {
    text(s.into())
        .font(font(size, weight))
        .color(c(color))
        .truncate()
}
pub(super) fn action(node: El, key: &str, name: &str) -> El {
    node.key(key.to_owned())
        .label(name.to_owned())
        .role("button")
        .cursor(Cursor::Pointer)
        .focusable(true)
        .hover_fill(c(0x253556))
        .hover_border(c(0x46639a))
        .press_scale(0.975)
}
fn press(key: &str, title: &str, on: bool, f: impl Fn(&mut State) + 'static) -> El {
    let mut button = action(
        row()
            .gap(6.)
            .h(32.)
            .px(12.)
            .center()
            .radius(8.)
            .fill(c(if on { 0x263e79 } else { PANEL }))
            .border(1., c(if on { 0x4161a6 } else { EDGE })),
        key,
        title,
    );
    let symbol = match key {
        "share" => Some(&SHARE),
        "local" => Some(&MONITOR),
        "reset" => Some(&RESET),
        _ => None,
    };
    if let Some(glyph) = symbol {
        button = button.child(icon(glyph, 15.).color(c(if on { BLUE } else { SUB })));
    }
    button
        .child(label(title, 12., 600., if on { INK } else { SUB }))
        .on_press(f)
}
fn toggle(on: bool) -> El {
    el().size(34., 20.)
        .radius(10.)
        .gradient(
            c(if on { 0x649aff } else { 0x485572 }),
            c(if on { ACCENT } else { 0x364058 }),
        )
        .child(
            el().size(14., 14.)
                .radius(7.)
                .fill(c(0xffffff))
                .absolute(if on { 17. } else { 3. }, 3.),
        )
}
fn badge(app: &App, size: f32) -> El {
    if let Some(image) = &app.icon {
        el().size(size, size).pixels_fit(image, SurfaceFit::Fit)
    } else {
        row()
            .size(size, size)
            .center()
            .radius(9.)
            .fill(c(0x2d3e61))
            .child(label(
                app.name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .to_string(),
                16.,
                700.,
                BLUE,
            ))
    }
}
fn status(s: &State, details: bool, narrow: bool) -> El {
    let antigravity = details
        && s.detail
            .is_some_and(|i| s.apps[i].name.eq_ignore_ascii_case("Antigravity"));
    let (msg, color) = if s.read_only {
        ("Can't read settings. Changes locked.", WARN)
    } else if s.save_error {
        ("Save failed. Previous rules kept.", WARN)
    } else if details && s.detail.is_some_and(|i| s.detached(i)) {
        ("Restore the DLL link to use these rules.", WARN)
    } else if s.prefs.paused {
        ("Runtime paused. Open Settings to resume.", WARN)
    } else if s.runtime.is_none() && s.rules.needs_runtime() {
        ("DLL unavailable. Rules only.", WARN)
    } else if details && s.detail == Some(0) {
        if s.session.failed() {
            ("Window unavailable. Try again.", WARN)
        } else if s.flags(0) & ENABLED == 0 {
            ("Turn on Lab to open the share and local views.", SUB)
        } else {
            ("Share only the OopsieVeil Share window.", SUB)
        }
    } else if details && s.source_error {
        (
            "Selection cancelled or unavailable. Try a local text file.",
            WARN,
        )
    } else if antigravity {
        (
            if narrow {
                "Source screenshots can show originals."
            } else {
                "Source screenshots can show originals. Share only OopsieVeil Share · Live."
            },
            WARN,
        )
    } else if s.live.is_some() && s.keep_after_close() {
        (
            if narrow {
                "Sharing continues after closing this panel."
            } else {
                "Share only Share · Live. Closing this panel keeps the source connected."
            },
            WARN,
        )
    } else if s.live.is_some() {
        (
            if narrow {
                "Only share OopsieVeil Share · Live."
            } else {
                "Only share OopsieVeil Share · Live. Originals stay visible in the source app."
            },
            WARN,
        )
    } else if details && s.detail.is_some_and(|i| s.flags(i) & ENABLED == 0) {
        ("Turn on this profile to choose a window or text file.", SUB)
    } else if details {
        (
            if narrow {
                "Originals stay visible in the source app."
            } else {
                "Originals stay visible in the source app. Only share OopsieVeil Share · Live."
            },
            WARN,
        )
    } else if s.discovery_error {
        ("App scan failed. Try Refresh.", WARN)
    } else if s.loading.is_some() {
        ("Reading Windows apps…", SUB)
    } else if narrow {
        ("Use … to pick a source. Apps stay unchanged.", SUB)
    } else {
        (
            "Open … to pick a source. Profiles only change the separate Share view.",
            SUB,
        )
    };
    let notice = row()
        .items_center()
        .gap(8.)
        .h(if antigravity { 17. } else { 32. })
        .w_full()
        .child(el().size(6., 6.).radius(3.).fill(c(color)))
        .child(
            label(msg, 12., 450., color)
                .grow(1.)
                .help_when_truncated(msg),
        );
    if !antigravity {
        return notice;
    }
    let tip = if narrow {
        "Antigravity settings → Account → Hide name and email"
    } else {
        "In Antigravity, try Settings → Account → Hide name and email. Verify before sharing."
    };
    col()
        .key("antigravity-privacy")
        .w_full()
        .h(38.)
        .gap(2.)
        .child(notice)
        .child(
            label(tip, if narrow { 11.5 } else { 12. }, 530., BLUE)
                .w_full()
                .help_when_truncated(tip),
        )
}

fn card(s: &State, i: usize) -> El {
    let app = &s.apps[i];
    let bits = s.flags(i);
    let enabled = bits & ENABLED != 0;
    let count = (bits & HIDE_ALL).count_ones();
    let note = if s.detached(i) {
        "Unlinked".to_string()
    } else if !enabled {
        "Off".to_string()
    } else if i != 0 && !s.watching(i) {
        "No source".to_string()
    } else if app.likely_game {
        format!("{count}/7")
    } else if count == 7 {
        "Replace all".to_string()
    } else {
        format!("Replace {count} of 7")
    };
    let scope = if s.watching(i) {
        "Live view"
    } else if i == 0 {
        "Lab"
    } else if app.likely_game {
        "Game?"
    } else {
        "Profile"
    };
    let name = format!("{} · {scope} · {note}", app.name);
    let summary = format!("{scope}  ·  {note}");
    let more = format!("Rules and DLL link for {}", app.name);
    let body = action(
        row()
            .h_full()
            .items_center()
            .gap(11.)
            .pl(12.)
            .grow(1.)
            .radius(11.),
        &format!("toggle-{i}"),
        &name,
    )
    .role("switch")
    .checked(enabled)
    .child(badge(app, 36.))
    .child(
        col()
            .grow(1.)
            .min_w(0.)
            .gap(2.)
            .child(
                label(&app.name, 14., 600., INK)
                    .w_full()
                    .help_when_truncated(app.name.clone()),
            )
            .child(label(
                summary,
                11.5,
                450.,
                if !enabled {
                    SUB
                } else if count < 7 {
                    WARN
                } else if i == 0 {
                    MINT
                } else {
                    SUB
                },
            )),
    )
    .child(toggle(enabled))
    .on_press(move |s: &mut State| s.toggle(i));
    let arrow = action(
        row().size(38., CARD_HEIGHT - 2.).center().radius(10.),
        &format!("rules-{i}"),
        &more,
    )
    .help(more)
    .child(icon(&MORE, 19.).color(c(SUB)))
    .on_press(move |s: &mut State| s.detail = Some(i));
    row()
        .grow(1.)
        .min_w(0.)
        .h(CARD_HEIGHT)
        .items_center()
        .radius(12.)
        .gradient(
            c(if i == 0 { 0x1b2d49 } else { 0x192237 }),
            c(if i == 0 { 0x15243e } else { PANEL }),
        )
        .border(
            1.,
            c(if i == 0 {
                0x345285
            } else if count < 7 && enabled {
                0x36517e
            } else {
                EDGE
            }),
        )
        .child(body)
        .child(arrow)
}

fn columns(width: f32) -> usize {
    ((width - 24.) / 302.).floor().clamp(1., 4.) as usize
}

fn list(s: &State, width: f32, reduced: bool) -> El {
    let narrow = width < 530.;
    let visible = s.matches();
    let cols = columns(width);
    let ready = s.runtime.is_some();
    let (badge_text, dot) = if ready {
        ("DLL ready", MINT)
    } else if s.prefs.paused {
        ("DLL paused", WARN)
    } else if s.rules.needs_runtime() {
        ("DLL offline", WARN)
    } else {
        ("DLL idle", SUB)
    };
    let mut heading = row()
        .items_center()
        .gap(12.)
        .w_full()
        .h(68.)
        .child(el().key("app-icon").size(46., 46.).pixels(&s.logo))
        .child(
            col()
                .grow(1.)
                .gap(1.)
                .child(label("OopsieVeil", 24., 720., INK))
                .child(
                    row()
                        .items_center()
                        .gap(6.)
                        .child(el().size(6., 6.).radius(3.).fill(c(dot)))
                        .child(label(badge_text, 12., 500., dot)),
                ),
        );
    heading = heading.child(
        action(
            row()
                .size(34., 34.)
                .center()
                .radius(17.)
                .fill(c(0x111931))
                .border(1., c(0x445682)),
            "settings",
            "Settings",
        )
        .help("Settings")
        .child(icon(&OPTIONS, 19.).color(c(INK)))
        .on_press(|s: &mut State| {
            s.settings_open = true;
            if !s.headless {
                s.login = super::settings::login_status(false);
            }
        }),
    );
    if !reduced {
        let (glyph, name) = if s.motion_paused {
            (&PLAY, "Resume animation")
        } else {
            (&PAUSE, "Pause animation")
        };
        heading = heading.child(
            action(
                row()
                    .size(32., 32.)
                    .center()
                    .radius(16.)
                    .fill(c(0x111931))
                    .border(1., c(0x445682)),
                "motion",
                name,
            )
            .help(name)
            .child(icon(glyph, 15.).color(c(INK)))
            .on_press(|s: &mut State| s.motion_paused = !s.motion_paused),
        );
    }
    let mut search = row()
        .grow(1.)
        .h(38.)
        .items_center()
        .gap(8.)
        .px(11.)
        .fill(c(PANEL))
        .radius(9.)
        .border(1., c(EDGE))
        .child(icon(&SEARCH, 17.).color(c(SUB)))
        .child(
            text_input(&s.search, font(14., 450.))
                .grow(1.)
                .key("search")
                .label("Search apps")
                .color(c(INK))
                .placeholder("Search apps", c(SUB))
                .on_edit(|s: &mut State| &mut s.search)
                .on_input_change(|s: &mut State, tx| {
                    tx.scroll_to_y(if s.exceptions { "custom-list" } else { "apps" }, 0.)
                }),
        );
    if !s.search.text.is_empty() {
        search = search.child(
            action(
                row().size(24., 24.).center().radius(6.),
                "clear",
                "Clear search",
            )
            .child(icon(&CLEAR, 16.).color(c(SUB)))
            .on_press(|s: &mut State| s.search = TextEdit::new("")),
        );
    }
    let toolbar = row().w_full().items_center().gap(8.).child(search).child(
        action(
            row()
                .size(38., 38.)
                .center()
                .fill(c(PANEL))
                .border(1., c(EDGE))
                .radius(9.),
            "refresh",
            "Refresh apps",
        )
        .help("Refresh apps")
        .child(icon(&RELOAD, 18.).color(c(SUB)))
        .on_press(State::refresh),
    );
    let tabs = row()
        .w_full()
        .items_center()
        .gap(6.)
        .child(press("all", "All apps", !s.exceptions, |s| {
            s.exceptions = false
        }))
        .child(press("exceptions", "Customized", s.exceptions, |s| {
            s.exceptions = true
        }))
        .child(el().grow(1.))
        .child(
            label(
                format!(
                    "{} {}",
                    visible.len(),
                    if visible.len() == 1 { "app" } else { "apps" }
                ),
                12.,
                500.,
                SUB,
            )
            .min_w(0.)
            .shrink(),
        )
        .child(press(
            "bulk",
            if width < 480. {
                "Manage"
            } else {
                "Bulk actions"
            },
            false,
            |s| s.bulk = Some(Scope::All),
        ));
    let mut items = col()
        .key(if s.exceptions { "custom-list" } else { "apps" })
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .gap(8.)
        .pb(4.);
    if !visible.is_empty() {
        let keys = visible.clone();
        items = items.child(
            col()
                .w_full()
                .key("app-rows")
                .gap(8.)
                .growth(rune::GrowthSpec::default())
                .virtual_rows(
                    visible.len().div_ceil(cols),
                    CARD_HEIGHT,
                    move |s: &State, n| {
                        std::borrow::Cow::Borrowed(s.apps[keys[n * cols]].id.as_str())
                    },
                    move |s: &State, n| {
                        let chunk = &visible[n * cols..((n + 1) * cols).min(visible.len())];
                        let mut line = row().w_full().gap(8.).h(CARD_HEIGHT);
                        for &i in chunk {
                            line = line.child(card(s, i));
                        }
                        for _ in chunk.len()..cols {
                            line = line.child(el().grow(1.));
                        }
                        line
                    },
                ),
        );
    } else {
        items = items.child(
            col()
                .w_full()
                .h(130.)
                .center()
                .gap(6.)
                .child(label(
                    if s.search.text.is_empty() {
                        "No custom rules yet"
                    } else {
                        "No matching apps"
                    },
                    16.,
                    600.,
                    INK,
                ))
                .child(label(
                    "Try another search or select All apps.",
                    12.,
                    400.,
                    SUB,
                )),
        );
    }
    col()
        .w_full()
        .h_full()
        .gap(10.)
        .px(18.)
        .pt(6.)
        .pb(5.)
        .child(heading)
        .child(toolbar)
        .child(tabs)
        .child(items)
        .child(if s.live.is_some() {
            press("stop-live", "Stop source", true, |s| s.live = None)
        } else {
            status(s, false, narrow)
        })
}

fn bulk(s: &State) -> El {
    let scope = s.bulk.unwrap_or(Scope::All);
    let count = (0..s.apps.len())
        .filter(|&i| scope.includes(s.flags(i)))
        .count();
    let games = s.apps.iter().filter(|app| app.likely_game).count();
    let linked = (0..s.apps.len())
        .filter(|&i| scope.includes(s.flags(i)) && !s.detached(i))
        .count();
    let header = row()
        .w_full()
        .h(44.)
        .items_center()
        .gap(10.)
        .child(
            action(
                row().size(34., 34.).center().radius(9.).fill(c(PANEL)),
                "back",
                "Back to apps",
            )
            .child(icon(&BACK, 18.).color(c(INK)))
            .on_press(State::back),
        )
        .child(el().key("app-icon").size(34., 34.).pixels(&s.logo))
        .child(label("Bulk actions", 20., 680., INK));
    let mut content = col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .gap(14.)
        .key("bulk-scroll")
        .scroll(ScrollSpec::default());
    if s.loading.is_some() || s.discovery_error || s.read_only {
        return col()
            .w_full()
            .h_full()
            .padding(18.)
            .gap(16.)
            .child(header)
            .child(label(
                if s.read_only {
                    "Settings are read-only."
                } else if s.loading.is_some() {
                    "Reading Windows apps…"
                } else {
                    "App list incomplete. Go back and refresh."
                },
                13.,
                500.,
                WARN,
            ));
    }
    let block = || {
        col()
            .w_full()
            .gap(12.)
            .padding(14.)
            .radius(12.)
            .fill(c(PANEL))
            .border(1., c(EDGE))
    };
    let toggle_games = action(
        row().w_full().h(30.).items_center().gap(8.).radius(8.),
        "games",
        "Include possible games when enabling",
    )
    .role("switch")
    .checked(s.include_games)
    .child(toggle(s.include_games))
    .child(label(
        format!("Include possible games ({games})"),
        13.,
        500.,
        SUB,
    ))
    .on_press(|s: &mut State| {
        s.include_games = !s.include_games;
        s.feedback = None;
    });
    let apps = block()
        .child(label("App switches", 16., 650., INK))
        .child(
            label(
                "Switches apply to the full list, even during search.",
                12.,
                450.,
                SUB,
            )
            .help_when_truncated("Applies to the full list, regardless of search."),
        )
        .child(toggle_games)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.)
                .child(press("enable-all", "Enable all", true, |s| {
                    s.batch_edit(Edit::Enable)
                }))
                .child(press("disable-all", "Disable all", false, |s| {
                    s.batch_edit(Edit::Disable)
                })),
        );
    let mut tabs = row().w_full().gap(6.);
    for (key, title, choice) in [
        ("scope-all", "All", Scope::All),
        ("scope-on", "Enabled", Scope::Enabled),
        ("scope-off", "Disabled", Scope::Disabled),
    ] {
        tabs = tabs.child(press(key, title, scope == choice, move |s| {
            s.bulk = Some(choice);
            s.feedback = None;
        }));
    }
    let links = block()
        .child(
            row()
                .w_full()
                .items_center()
                .child(label("DLL links", 16., 650., INK).grow(1.))
                .child(label(
                    format!("{linked} of {count} linked"),
                    12.,
                    550.,
                    BLUE,
                )),
        )
        .child(
            label(
                "Keeps app switches, field choices and the DLL file.",
                12.,
                450.,
                SUB,
            )
            .help_when_truncated("Keeps app switches, field choices and the DLL file."),
        )
        .child(tabs)
        .child(
            row()
                .w_full()
                .gap(8.)
                .child(press("remove-links", "Remove links", false, |s| {
                    s.batch_edit(Edit::Detach)
                }))
                .child(press("restore-links", "Restore links", true, |s| {
                    s.batch_edit(Edit::Restore)
                })),
        );
    content = content.child(apps).child(links);
    let (msg, color) = if s.save_error {
        ("Save failed. Previous rules kept.", WARN)
    } else if s.prefs.paused {
        ("Runtime paused. Open Settings to resume.", WARN)
    } else if s.runtime.is_none() && s.rules.needs_runtime() {
        ("DLL unavailable. Rules only.", WARN)
    } else if let Some(text) = &s.feedback {
        (text.as_str(), MINT)
    } else {
        (
            "Switches never start window capture. Pick a source separately.",
            SUB,
        )
    };
    col()
        .w_full()
        .h_full()
        .padding(18.)
        .gap(14.)
        .child(header)
        .child(content)
        .child(label(msg, 12., 500., color))
}

const FIELDS: [&str; 7] = [
    "Email",
    "Password",
    "IPv4",
    "IPv6",
    "Wallet",
    "MAC address",
    "UUID",
];

fn mode_editor(s: &State, i: usize, draft: &Editor, width: f32, compact: bool) -> El {
    let gap = if compact { 6. } else { 12. };
    let n = draft.field;
    let app = &s.apps[i];
    let choice = draft.choice();
    let preview = if choice.is_none() {
        "Enter a valid replacement".to_owned()
    } else if s.detached(i) || s.flags(i) & ENABLED == 0 {
        "Enable and link this app to preview".to_owned()
    } else {
        s.runtime
            .as_ref()
            .and_then(|dll| {
                super::share::replacement(
                    dll,
                    s.session.seed,
                    veil_bridge::REPLACE_ALL,
                    n,
                    super::VALUES[n],
                    choice.as_ref()?,
                )
            })
            .unwrap_or_else(|| "Preview unavailable".to_owned())
    };
    let header = row()
        .w_full()
        .h(44.)
        .items_center()
        .gap(10.)
        .child(
            action(
                row().size(34., 34.).center().radius(9.).fill(c(PANEL)),
                "back-fields",
                "Back to fields",
            )
            .child(icon(&BACK, 18.).color(c(INK)))
            .on_press(State::back),
        )
        .child(badge(app, 36.).key("app-icon"))
        .child(
            label(&app.name, 17., 650., INK)
                .grow(1.)
                .min_w(0.)
                .help_when_truncated(app.name.clone()),
        );
    let mut options = row().w_full().gap(6.);
    for (kind, key) in [
        (Kind::Random, "random"),
        (Kind::Custom, "custom"),
        (Kind::Placeholder, "placeholder"),
    ] {
        let on = draft.kind == kind;
        options = options.child(
            action(
                row()
                    .grow(1.)
                    .min_w(0.)
                    .h(39.)
                    .center()
                    .radius(9.)
                    .fill(c(if on { 0x294980 } else { PANEL }))
                    .border(1., c(if on { 0x759cff } else { EDGE })),
                key,
                kind.title(),
            )
            .role("radio")
            .checked(on)
            .child(label(kind.title(), 13., 620., if on { INK } else { SUB }))
            .on_press(move |s: &mut State| {
                if let Some(editor) = &mut s.editor {
                    editor.kind = kind;
                    if kind == Kind::Custom {
                        editor.all = false;
                    }
                }
            }),
        );
    }
    let mut content = col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .gap(gap)
        .key("mode-content")
        .scroll(ScrollSpec::default())
        .child(
            row()
                .w_full()
                .items_center()
                .gap(10.)
                .h(if compact { 30. } else { 38. })
                .child(field_icon(n))
                .child(label(format!("{} replacement", FIELDS[n]), 19., 680., INK)),
        )
        .child(options);
    if draft.kind == Kind::Custom {
        let hint = if matches!(n, 1 | 4) {
            "1–20 letters (A–Z), digits or hyphens"
        } else {
            "1–32 characters, up to 127 UTF-8 bytes"
        };
        content = content
            .child(
                text_input(&draft.text, font(15., 500.))
                    .w_full()
                    .h(40.)
                    .key("custom-value")
                    .label("Custom replacement")
                    .placeholder("Enter an invented value", c(SUB))
                    .padding(9.)
                    .radius(8.)
                    .fill(c(PANEL))
                    .border(1., c(0x445682))
                    .color(c(INK))
                    .on_edit(|s: &mut State| &mut s.editor.as_mut().unwrap().text),
            )
            .child(
                col()
                    .w_full()
                    .gap(3.)
                    .child(label(
                        hint,
                        12.,
                        500.,
                        if choice.is_none() { WARN } else { SUB },
                    ))
                    .child(label(
                        if s.prefs.autosave {
                            "Public alias · Saved locally in plain text"
                        } else {
                            "Public alias · Session only"
                        },
                        12.,
                        500.,
                        WARN,
                    )),
            );
    } else {
        let hint = match draft.kind {
            Kind::Placeholder => "Show a fixed label instead of the value.",
            _ if i == 0 => "Generate a new alias each session.",
            _ => "Keep each alias stable until you reconnect.",
        };
        content = content.child(label(hint, 13., 500., SUB)).child(
            action(
                row()
                    .w_full()
                    .h(44.)
                    .px(12.)
                    .radius(9.)
                    .fill(c(PANEL))
                    .items_center()
                    .gap(8.),
                "all-fields",
                "Set this mode for all fields in this app",
            )
            .role("switch")
            .checked(draft.all)
            .child(label("Apply to all fields in this app", 13., 550., INK).grow(1.))
            .child(toggle(draft.all))
            .on_press(|s: &mut State| {
                if let Some(e) = &mut s.editor {
                    e.all = !e.all;
                }
            }),
        );
        if draft.all {
            content = content.child(label(
                "Replaces any saved aliases for this app.",
                12.,
                550.,
                WARN,
            ));
        }
    }
    content = content.child(
        col()
            .w_full()
            .gap(6.)
            .padding(if compact { 8. } else { 14. })
            .radius(11.)
            .fill(c(0x101b30))
            .border(1., c(0x2a4268))
            .child(label("Sample output", 12., 600., BLUE))
            .child(
                label(
                    &preview,
                    if width < 510. { 14. } else { 17. },
                    580.,
                    if choice.is_some() { MINT } else { SUB },
                )
                .w_full()
                .help_when_truncated(preview),
            ),
    );
    let note = if s.save_error {
        "Save failed. Previous settings kept."
    } else if s.watching(i) {
        "Changing modes stops this source."
    } else if i == 0 && !s.session.samples() {
        "Changes reset Lab output to samples."
    } else if s.flags(i) & (1 << n) == 0 {
        "This field is off. Its original stays visible."
    } else {
        ""
    };
    let hint = if choice.is_none() {
        "Invalid entry will be discarded"
    } else if s.prefs.autosave {
        "Autosaves when you go back"
    } else {
        "Session only · Go back to apply"
    };
    let buttons = row()
        .w_full()
        .items_center()
        .gap(8.)
        .child(label(hint, 12., 500., SUB).grow(1.).min_w(0.))
        .child(press("discard", "Discard", false, |s| s.editor = None));
    col()
        .w_full()
        .h_full()
        .gap(gap)
        .padding(if compact { 10. } else { 18. })
        .child(header)
        .child(content)
        .child(label(note, 12., 550., WARN))
        .child(buttons)
}

fn detail(s: &State, i: usize, width: f32) -> El {
    let app = &s.apps[i];
    let flags = s.flags(i);
    let on = flags & ENABLED != 0;
    let header = row()
        .items_center()
        .gap(10.)
        .w_full()
        .h(44.)
        .child(
            action(
                row().size(34., 34.).center().radius(9.).fill(c(PANEL)),
                "back",
                "Back to apps",
            )
            .child(icon(&BACK, 18.).color(c(INK)))
            .on_press(State::back),
        )
        .child(badge(app, 36.).key("app-icon"))
        .child(
            label(&app.name, if width < 430. { 16. } else { 19. }, 680., INK)
                .grow(1.)
                .min_w(0.)
                .help_when_truncated(app.name.clone()),
        )
        .child(
            action(
                row()
                    .items_center()
                    .gap(8.)
                    .px(10.)
                    .h(34.)
                    .radius(17.)
                    .fill(c(0x111931))
                    .border(1., c(0x445682)),
                "enabled",
                "Enable app rules",
            )
            .role("switch")
            .checked(on)
            .child(label(if on { "On" } else { "Off" }, 13., 600., SUB))
            .child(toggle(on))
            .on_press(move |s: &mut State| s.toggle(i)),
        );
    let sub = row()
        .w_full()
        .items_center()
        .gap(8.)
        .child(
            label(
                if width < 510. {
                    "Fields"
                } else {
                    "What to replace"
                },
                16.,
                650.,
                INK,
            )
            .grow(1.),
        )
        .child(press(
            "link",
            if s.detached(i) {
                "Restore DLL link"
            } else {
                "Remove DLL link"
            },
            false,
            move |s| s.toggle_link(i),
        ))
        .child(press("reset", "Replace all", true, move |s| {
            s.reset_fields(i)
        }));
    let caption = if s.detached(i) {
        "DLL unlinked  ·  Settings preserved"
    } else if i == 0 && !s.session.samples() {
        "Share output"
    } else if on {
        "Sample data"
    } else {
        "Off  ·  Choose fields for when this app is on"
    };
    let mut rows = col()
        .key("fields")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .gap(6.);
    let modes = s.profiles.get(&app.id);
    for (n, title) in FIELDS.iter().enumerate() {
        let hidden = flags & (1 << n) != 0;
        let sample = s.preview(i, n);
        let desc = format!("Replace {title}");
        let tone = if hidden || !on { SUB } else { WARN };
        let values = if width < 510. {
            col()
                .grow(1.)
                .min_w(0.)
                .child(label(*title, 12., 600., INK))
                .child(
                    label(&sample, 11.5, 450., tone)
                        .w_full()
                        .help_when_truncated(sample),
                )
        } else {
            row()
                .grow(1.)
                .min_w(0.)
                .gap(8.)
                .items_center()
                .child(label(*title, 13., 550., INK).w(114.))
                .child(
                    label(&sample, 13., 450., tone)
                        .grow(1.)
                        .min_w(0.)
                        .help_when_truncated(sample),
                )
        };
        let mode = modes[n].kind.title();
        let choose = action(
            row()
                .size(if width < 510. { 99. } else { 114. }, 30.)
                .center()
                .radius(8.)
                .fill(c(0x1d2c49))
                .border(1., c(0x354c74)),
            &format!("mode-{n}"),
            &format!("{title} replacement mode: {mode}"),
        )
        .child(label(format!("{mode}  ›"), 12., 600., BLUE))
        .on_press(move |s: &mut State| s.open_editor(n));
        rows = rows.child(
            row()
                .w_full()
                .h(44.)
                .items_center()
                .gap(7.)
                .px(8.)
                .radius(9.)
                .fill(c(PANEL))
                .border(1., c(EDGE))
                .child(
                    action(
                        row()
                            .items_center()
                            .grow(1.)
                            .min_w(0.)
                            .h(38.)
                            .gap(8.)
                            .px(4.)
                            .radius(7.),
                        &format!("hide-{n}"),
                        &desc,
                    )
                    .role("switch")
                    .checked(hidden)
                    .child(field_icon(n))
                    .child(values)
                    .child(toggle(hidden))
                    .on_press(move |s: &mut State| s.category(i, n)),
                )
                .child(choose),
        );
    }
    let mut bar = row().w_full().items_center().gap(8.);
    if i == 0 && on && !s.detached(i) && s.runtime.is_some() {
        bar = bar
            .child(press("share", "Share view", true, State::share))
            .child(press("local", "Local view", false, State::local))
            .child(
                label(
                    if width < 510. {
                        if s.session.samples() {
                            "Samples"
                        } else {
                            "Live"
                        }
                    } else {
                        caption
                    },
                    12.,
                    500.,
                    SUB,
                )
                .grow(1.)
                .min_w(0.),
            );
    } else if i != 0 && on && !s.detached(i) && s.runtime.is_some() {
        if s.live.is_some() {
            bar = bar
                .child(press("stop-live", "Stop source", true, |s| s.live = None))
                .child(
                    label(
                        if s.watching(i) {
                            "Source connected  ·  Samples below"
                        } else {
                            "Another profile has a source"
                        },
                        12.,
                        500.,
                        SUB,
                    )
                    .grow(1.),
                );
        } else if s.pending.is_some() {
            bar = bar.child(press(
                "cancel-source",
                "Cancel selection",
                false,
                State::cancel_picker,
            ));
        } else if !s.can_connect(i) {
            bar = bar
                .child(press("confirm-live", "Allow originals", false, |s| {
                    s.allow_originals = true
                }))
                .child(label("Exceptions show original values", 12., 500., WARN).grow(1.));
        } else {
            bar = bar
                .child(press("pick-window", "Pick window", true, move |s| {
                    s.choose(i, false)
                }))
                .child(press("pick-file", "Watch file", false, move |s| {
                    s.choose(i, true)
                }))
                .child(
                    label(
                        if width < 530. {
                            "Samples"
                        } else {
                            "or drop a .txt file here  ·  Samples below"
                        },
                        12.,
                        500.,
                        SUB,
                    )
                    .grow(1.),
                )
                .key("drop-text")
                .on_drop_files(move |s: &mut State, paths, _| {
                    if let [path] = paths {
                        s.connect(i, super::live::Source::File(path.clone()));
                    }
                });
        }
    } else {
        bar = bar.child(label(caption, 12., 500., SUB));
    }
    col()
        .w_full()
        .h_full()
        .gap(9.)
        .px(18.)
        .pt(15.)
        .pb(5.)
        .child(header)
        .child(bar)
        .child(sub)
        .child(rows)
        .child(status(s, true, width < 530.))
}

fn setting(key: &str, title: &str, help: &str, on: bool, f: fn(&mut State)) -> El {
    action(
        row()
            .w_full()
            .h(64.)
            .px(13.)
            .gap(10.)
            .items_center()
            .radius(11.)
            .fill(c(PANEL))
            .border(1., c(EDGE)),
        key,
        title,
    )
    .role("switch")
    .checked(on)
    .child(
        col()
            .grow(1.)
            .min_w(0.)
            .gap(3.)
            .child(label(title, 14., 620., INK).w_full())
            .child(
                label(help, 12., 450., SUB)
                    .w_full()
                    .help_when_truncated(help.to_owned()),
            ),
    )
    .child(toggle(on))
    .on_press(f)
}

fn settings(s: &State, width: f32) -> El {
    let slim = width < 530.;
    let header = row()
        .w_full()
        .items_center()
        .h(46.)
        .gap(10.)
        .child(
            action(
                row().size(34., 34.).center().radius(9.).fill(c(PANEL)),
                "settings-back",
                "Back to apps",
            )
            .child(icon(&BACK, 18.).color(c(INK)))
            .on_press(State::back),
        )
        .child(el().key("app-icon").size(34., 34.).pixels(&s.logo))
        .child(label("Settings", 20., 680., INK).grow(1.))
        .child(
            action(
                row()
                    .h(32.)
                    .px(12.)
                    .center()
                    .radius(8.)
                    .fill(c(PANEL))
                    .border(1., c(EDGE)),
                "quit",
                "Quit app",
            )
            .child(label("Quit app", 12., 600., SUB))
            .on_press_tx(|s: &mut State, tx| {
                s.live = None;
                tx.quit();
            }),
        );
    let approved = s.login == rune::LoginItemStatus::RequiresApproval;
    let start_note = if approved {
        "Disabled in Windows Startup Apps"
    } else if slim {
        "Open at sign-in without a source"
    } else {
        "Open OopsieVeil at sign-in. Sources stay disconnected."
    };
    let controls = col()
        .key("preferences")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .gap(8.)
        .scroll(ScrollSpec::default())
        .child(setting(
            "login",
            "Start with Windows",
            start_note,
            s.login.is_enabled(),
            State::set_login,
        ))
        .child(setting(
            "minimized",
            "Start minimized",
            if slim {
                "Use the taskbar at sign-in"
            } else {
                "At sign-in, minimize to the taskbar. Manual launches open normally."
            },
            s.prefs.minimized,
            State::toggle_minimized,
        ))
        .child(setting(
            "keep-running",
            "Keep running on close",
            if slim {
                "Keep the loaded DLL, no tray icon"
            } else {
                "With the DLL loaded, closing keeps Share active. Reopen from Start."
            },
            s.prefs.keep_running,
            State::toggle_keep_running,
        ))
        .child(setting(
            "autosave",
            "Auto-save settings",
            if s.prefs.autosave {
                if slim {
                    "Remember rules and public aliases"
                } else {
                    "Remember app switches, DLL links, field modes and public aliases."
                }
            } else if slim {
                "Turn on to save session changes"
            } else {
                "Session only. Turning this on also saves current changes and aliases."
            },
            s.prefs.autosave,
            State::toggle_autosave,
        ))
        .child(setting(
            "runtime",
            "Runtime DLL",
            if slim {
                "Turn off to stop sharing and unload"
            } else {
                "Turn off to stop the source and unload the DLL. Profiles stay intact."
            },
            !s.prefs.paused,
            State::toggle_runtime,
        ));
    let (msg, color) = if s.read_only {
        ("Can't read settings.", WARN)
    } else if s.save_error {
        ("Could not save your changes.", WARN)
    } else if s.login_error || !s.login.is_supported() {
        ("Windows startup unavailable.", WARN)
    } else if approved {
        ("Check Startup Apps in Windows Settings.", WARN)
    } else if s.prefs.paused {
        ("DLL paused · Sources disconnected", SUB)
    } else if s.keep_after_close() {
        ("DLL loaded · Use Quit app to exit fully", MINT)
    } else if s.runtime.is_some() {
        ("DLL loaded · Closing exits the app", MINT)
    } else if s.rules.needs_runtime() {
        ("DLL unavailable · Check installation", WARN)
    } else {
        ("DLL idle · Enable a linked app to load it", SUB)
    };
    col()
        .w_full()
        .h_full()
        .padding(18.)
        .gap(14.)
        .child(header)
        .child(controls)
        .child(label(msg, 12., 550., color).w_full())
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let width = cx.window_size().0;
    let reduced = cx.is_reduced_motion();
    let body = match s.detail {
        None if s.settings_open => settings(s, width).key("settings-page"),
        None if s.bulk.is_some() => bulk(s).key("bulk-page"),
        None => list(s, width, reduced).key("app-page"),
        Some(i) => match &s.editor {
            Some(editor) => {
                mode_editor(s, i, editor, width, cx.window_size().1 < 460.).key("mode-page")
            }
            None => detail(s, i, width).key("detail-page"),
        },
    };
    let home = s.detail.is_none() && s.bulk.is_none() && !s.settings_open;
    backdrop(
        body,
        if home { 97. } else { 78. },
        !s.motion_paused && !reduced,
        if home { 1.0 } else { 0.72 },
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn grid_tracks_window_width() {
        for (width, expected) in [(360., 1), (610., 1), (720., 2), (980., 3), (1360., 4)] {
            assert_eq!(super::columns(width), expected);
        }
    }
}
