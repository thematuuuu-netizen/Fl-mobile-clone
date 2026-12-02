//! The main menu, opened from the app logo. It is a floating `menuFill` sheet on the right of the screen — inset
//! from the edges with rounded corners and a glass frame — 20 U wide by default or the whole screen if that is
//! narrower (or portrait); a drag on its left edge widens or narrows it, and the width is kept in the settings:
//! - a header with `Help` at the left, the close X at the right, and centred between them the logo glyph, [`APP_NAME`]
//!   and our version;
//! - a glass segmented control `SONGS PROJECT SETTINGS UPDATES` across the panel (a glass platter with
//!   a sliding indicator pill under the selected tab's label; no UPDATES on the web, which is always
//!   current; #66);
//! - the active tab below.
//!
//! [`MainMenu::show`] paints it and returns what the user asked for as a [`MainMenuAction`]; the app routes those
//! (opening, saving …). The close X, a click outside the panel, or Escape closes the menu; the header itself does not.
//! SETTINGS shows the [`SettingsTab`] in [`shell_layout`]'s content rect; its `Theme creator` `Edit` shows the THEME
//! CREATOR page there ([`theme_creator`]), with the pill still under SETTINGS and the app behind undimmed. `Help` opens
//! the Help menu.

use eframe::egui::{
    Align, Align2, Color32, CornerRadius, Id, Painter, Pos2, Rect, Response, RichText, Sense,
    TextEdit, Ui, emath::TSTransform, pos2, vec2,
};

use crate::APP_NAME;
use crate::icons::{IconId, draw_icon};
use crate::metrics::{FontSize, Metrics};
use crate::settings::Settings;
use crate::theme::DISABLED_ALPHA;
use crate::ui::buttons::{
    boxed_circle_button, close_x, filled_circle_button, outline_circle_button,
};
use crate::ui::popup::{PopupItem, PopupResult};
use crate::ui::scroller::{Axis, Scroller, Y, Zones};
use crate::ui::settings_tab::SettingsTab;
use crate::ui::widgets::{Button, button, text_label, truncated};
use crate::ui::{UiCtx, anim};

mod file_ops;
pub mod library;
mod project;
mod songs;
mod theme_creator;
// Not on the web, always current, nor on iOS, which a sideloading app updates.
#[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
mod updates;

pub(crate) use file_ops::rename_shadowed_folders;
#[cfg(not(target_arch = "wasm32"))]
pub use file_ops::reveal;
pub(crate) use file_ops::{
    CONVERTING, FILE_MANAGER, FileActions, MenuState, Opt, Step, delete, options_menu,
};
pub use library::{MemoryLibrary, SONGS_FOLDER, SongEntry, SongLibrary};
#[cfg(not(target_arch = "wasm32"))]
pub use library::{NativeLibrary, app_data_dir, songs_dir, user_dir};
pub use project::{
    ProjectInfo, TEMPO_RANGE, duration, link_url, meta_secs, meta_time, tempo_step, thousands,
};
pub(crate) use songs::bin_crumb;
pub use songs::visible;
pub use songs::{SongsPreview, Sort};

// Sizes in U.
const PANEL_W: f32 = 20.0;
/// A drag on the drawer's left edge keeps its width inside these, in U.
pub const MENU_W_MIN: f32 = 13.0;
pub const MENU_W_MAX: f32 = 32.0;
/// The floating sheet's inset from the screen's edges, and its corner radius, in U.
const SHEET_INSET: f32 = 0.25;
const SHEET_RADIUS: f32 = 0.5;
/// The sheet edge's drag strip reaches this far either side of the edge, in U.
const EDGE_REACH: f32 = 0.3;
const HEADER_H: f32 = 1.75;
const TAB_H: f32 = 1.25;
/// The segmented control's height: the repo's `GlassDefaults.heightControl` (32 pt), one U in the app.
/// The labels are 8 pt — the repo's 13 pt is the literal conversion, but the app's Pt6 is too small for
/// a touch UI's primary navigation, so one step up (the label keeps the same ratio to the control as
/// the old 10 pt label to its 1.25 U strip). The selected label is magnified 1.16× inside the lens
/// (the repo's `IndicatorLensOptics.magnification`).
const SEGMENTED_H: f32 = 1.0;
const SEGMENTED_LABEL_PT: f32 = 8.0;
const SEGMENTED_LENS_MAG: f32 = 1.16;
/// The indicator's overshoot past a segment while it travels, in U (the repo's
/// `IndicatorLensOptics.segmentedControl` expansion, 12 px horizontal / 8 px vertical).
const SEGMENTED_EXPAND_X: f32 = 0.375;
const SEGMENTED_EXPAND_Y: f32 = 0.25;
/// The indicator's spring while it travels (the app's house spring, 340 / 24); while a finger drags it
/// the spring is stiff enough to track 1:1.
const SEGMENTED_SPRING_STIFFNESS: f32 = 340.0;
const SEGMENTED_SPRING_DAMPING: f32 = 24.0;
const SEGMENTED_DRAG_STIFFNESS: f32 = 2000.0;
const SEGMENTED_DRAG_DAMPING: f32 = 80.0;
/// The trailing edge's spring: slow (the repo's `trailingDuration` 660 ms), so it lags and squishes.
const SEGMENTED_TRAIL_STIFFNESS: f32 = 90.0;
/// The trailing edge's damping (critically damped, so it never rings past the lead).
const SEGMENTED_TRAIL_DAMPING: f32 = 12.0;
/// Inset of the header, tab strip and content from the panel's edges, and the gap under the tab strip.
const PAD: f32 = 0.5;
const GAP: f32 = 0.25;
/// `Help`'s and the close X's cells at the header's ends.
const HEADER_CELL: f32 = 2.0;
/// The close X's icon size factor.
const CLOSE_ICON: f32 = 0.6;
/// A tab under the mouse: `text` at this alpha over its cell.
const TAB_HOVER_ALPHA: f32 = 0.05;
/// A tab label too wide for its cell keeps this many characters after its middle ellipsis.
const TAB_TAIL_K: usize = 5;
/// A text field's empty-field hint and selection fill: `text` at this alpha. Not a disabled state (that is
/// [`DISABLED_ALPHA`]), though the same value.
const HINT_ALPHA: f32 = 0.3;

/// The version shown after the app name.
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// The main menu's tabs, in strip order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Songs,
    Project,
    /// The settings page ([`SettingsTab`]).
    Settings,
    /// In-app updates (`updates.rs`); not on the web.
    Updates,
    /// SETTINGS' theme creator ([`theme_creator`]): no cell of the tab row, which keeps SETTINGS underlined.
    ThemeCreator,
}

impl Tab {
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
    pub const ALL: [Tab; 4] = [Tab::Songs, Tab::Project, Tab::Settings, Tab::Updates];
    #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
    pub const ALL: [Tab; 3] = [Tab::Songs, Tab::Project, Tab::Settings];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Songs => "SONGS",
            Tab::Project => "PROJECT",
            Tab::Settings => "SETTINGS",
            Tab::Updates => "UPDATES",
            Tab::ThemeCreator => "THEME CREATOR",
        }
    }
}

/// What the user asked the main menu for. The app routes them; the menu changes nothing outside itself, except the
/// metadata texts it edits in [`ProjectInfo`].
#[derive(Clone, Debug, PartialEq)]
pub enum MainMenuAction {
    /// Close the menu: the close X, a click outside the panel, or Escape.
    Close,
    /// SONGS `New` (or its menu's `Empty`), then the Song options dialog's `OK`: a new empty song with these options.
    NewSong(crate::ui::song_options::SongOptions),
    /// A template picked from SONGS `New`'s menu: a new untitled song from the `.songtmpl` at this path, in
    /// [`crate::content::factory`] or in the library ([`SongLibrary::templates`]).
    NewFromTemplate(std::path::PathBuf),
    /// PROJECT `Save`, or a swipe on SONGS `Save`.
    Save,
    /// PROJECT `Save New`, or a tap on SONGS `Save`: save under a new name.
    SaveNew,
    /// SONGS `Import` (`Import file` in its menu, where there is one): the operating system's file picker.
    Import,
    /// SONGS `Import`'s `Import folder` (not on the web): the folder picker, then the folder's files into the user
    /// folder ([`crate::project_files::ProjectFiles::pick_folder`]).
    ImportFolder,
    /// A song or an archive in the SONGS list: open the file at this [`SongEntry::path`] (read it with
    /// [`SongLibrary::read`]).
    Open(std::path::PathBuf),
    /// SONGS `Unzip` on the archive at this [`SongEntry::path`]: extract it, and show how it went.
    Unzip(std::path::PathBuf),
    /// PROJECT `-` / `+`: the new tempo in BPM, already kept in [`TEMPO_RANGE`].
    SetTempo(f64),
    /// PROJECT `Samplerate:` (PR #87): the project's new sample rate in Hz, one of [`crate::song::SAMPLE_RATES`], or 0
    /// for the output's own.
    SetSampleRate(u32),
    /// PROJECT `Reset` next to the time spent. The app asks, then sets it to 0.
    ResetTimeSpent,
    /// PROJECT `Hide` next to the time spent. The app asks, then sets it to −1 (META@256).
    HideTimeSpent,
    /// PROJECT `Lock metadata forever`. The app asks, then sets the song's lock (META@776), which
    /// [`ProjectInfo::metadata_locked`] shows.
    LockMetadata,
    /// PROJECT `Open` next to the online link: open this address ([`link_url`]) in the browser.
    OpenLink(String),
    /// A SONGS file action failed: show this message with `OK`.
    Message(String),
    /// SONGS `Delete permanently`: ask this question, `Yes` / `No`, and hand the answer to
    /// [`MainMenu::delete_answered`].
    ConfirmDelete(String),
    /// PROJECT `Quick Render`: render the last audio format with the current render options, no dialog.
    QuickRender,
    /// SETTINGS `Open folder` or `Open user folder`: show the folder this file is in (the Original Content folder's
    /// README, the user folder's `My Songs`) in the system's file manager.
    Reveal(std::path::PathBuf),
    /// SETTINGS `Restore demo songs`: write our demo songs into the library again
    /// ([`crate::content::restore_demo_songs`]).
    RestoreDemoSongs,
    /// Help → `What's new`: show the What's New dialog.
    WhatsNew,
    /// The theme creator's `Save`: write this theme into the user's themes ([`crate::theme::THEMES_FOLDER`]).
    SaveTheme(crate::theme::Theme),
    /// The theme creator's `Export`: write this theme where the user puts it.
    ExportTheme(crate::theme::Theme),
    /// The theme creator's `Import`: the file picker, then [`MainMenu::theme_imported`].
    ImportTheme,
    /// PROJECT `View project versions` (#69): the versions window.
    ViewVersions,
    /// SONGS: a tap previews the audio file at this path (#106, #123). Decode it for the sample strip
    /// ([`SongsPreview::decoded`]), which plays it.
    Preview(std::path::PathBuf),
    /// SONGS `Send to playlist` (#106): each of these audio files on a new audio track, its clip at the playhead.
    SendToPlaylist(Vec<std::path::PathBuf>),
    /// PROJECT Performance `Clear`: the app's counters start from zero (#124).
    ClearPerformance,
}

/// The Help menu's links, after `What's new`: the project's own pages.
pub const HELP_LINKS: [(&str, &str); 2] = [
    ("User manual", "https://github.com/daijro/honeydew#readme"),
    (
        "Report a problem",
        "https://github.com/daijro/honeydew/issues",
    ),
];

/// The Help menu at `at`: `What's new` (item 0), then [`HELP_LINKS`].
fn help_menu(ctx: &eframe::egui::Context, cx: &UiCtx, id: Id, at: Pos2) -> PopupResult<usize> {
    let labels = std::iter::once("What's new").chain(HELP_LINKS.iter().map(|l| l.0));
    let items: Vec<PopupItem<usize>> = (labels.enumerate())
        .map(|(row, label)| PopupItem::new(row, 0, row, label))
        .collect();
    crate::ui::preset_picker::modal(ctx, cx, id, at, &items)
}

/// Where the menu's parts go on a screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellLayout {
    /// The floating sheet: on the right of the screen, inset from its edges, the drawer's width
    /// ([`shell_layout_w`]), or the whole screen if that is narrower or portrait
    /// ([`is_portrait`](crate::metrics::is_portrait)).
    pub panel: Rect,
    pub header: Rect,
    /// Directly under the header, across the whole panel.
    pub tabs: Rect,
    /// Where the active tab draws: the settings page goes here.
    pub content: Rect,
}

/// Lays the menu out on `screen` at the default width.
pub fn shell_layout(screen: Rect, m: &Metrics) -> ShellLayout {
    shell_layout_w(screen, m, PANEL_W)
}

/// Lays the menu out on `screen`, the drawer `width_u` wide (clamped to
/// [`MENU_W_MIN`]..=[`MENU_W_MAX`]) unless the screen is portrait or narrower than the drawer, where the
/// sheet takes the whole screen and there is nothing to float.
pub fn shell_layout_w(screen: Rect, m: &Metrics, width_u: f32) -> ShellLayout {
    let w = match crate::metrics::is_portrait(screen) {
        true => screen.width(),
        false => m
            .u(width_u.clamp(MENU_W_MIN, MENU_W_MAX))
            .min(screen.width()),
    };
    let panel = match w >= screen.width() {
        true => screen.with_min_x(screen.right() - w),
        false => Rect::from_min_max(
            pos2(
                screen.right() - m.u(SHEET_INSET) - w,
                screen.top() + m.u(SHEET_INSET),
            ),
            pos2(
                screen.right() - m.u(SHEET_INSET),
                screen.bottom() - m.u(SHEET_INSET),
            ),
        ),
    };
    let inner = panel.shrink(m.u(PAD));
    let header = inner
        .with_min_y(panel.top())
        .with_max_y(panel.top() + m.u(HEADER_H));
    let tabs = Rect::from_x_y_ranges(
        panel.x_range(),
        header.bottom()..=header.bottom() + m.u(TAB_H),
    );
    let content = inner.with_min_y(tabs.bottom() + m.u(GAP));
    ShellLayout {
        panel,
        header,
        tabs,
        content,
    }
}

/// The main menu's state: the active tab and each tab's own state.
#[derive(Default)]
pub struct MainMenu {
    pub tab: Tab,
    songs: songs::SongsTab,
    project: project::ProjectTab,
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
    updates: updates::UpdatesTab,
    /// The Help menu, open at this point (the `Help` button's centre).
    help_menu: Option<Pos2>,
    creator: theme_creator::ThemeCreator,
}

impl MainMenu {
    /// A menu showing `tab`.
    pub fn new(tab: Tab) -> Self {
        Self {
            tab,
            ..Self::default()
        }
    }

    /// Shows PROJECT and scrolls its Performance block into view as it draws (the CPU / RAM labels' tap).
    pub fn show_performance(&mut self) {
        self.project.show_performance();
    }

    /// The theme `Import` read: the theme creator loads it, as the theme in use.
    pub fn theme_imported(&mut self, theme: crate::theme::Theme, settings: &mut Settings) {
        self.creator.load(theme, false, settings);
    }

    /// Reads the SONGS folder again on the next frame: call it after the library changed (a song was saved).
    pub fn refresh(&mut self) {
        self.songs.refresh();
    }

    /// The factory whose `Templates` SONGS `New`'s menu lists ([`crate::content::factory`] until set; tests set a fake).
    pub fn set_factory(&mut self, factory: &'static crate::content::Factory) {
        self.songs.factory = Some(factory);
    }

    /// The folder open in the SONGS tab, `None` at its root.
    pub fn songs_folder(&self) -> Option<&std::path::Path> {
        self.songs.folder()
    }

    /// SONGS' preview of an audio file (#106).
    pub fn songs_preview(&mut self) -> &mut SongsPreview {
        &mut self.songs.preview
    }

    /// The answer to [`MainMenuAction::ConfirmDelete`]'s question: `yes` deletes for good. Returns a failure's
    /// [`MainMenuAction::Message`].
    pub fn delete_answered(
        &mut self,
        yes: bool,
        library: &mut dyn SongLibrary,
    ) -> Option<MainMenuAction> {
        self.songs.delete_answered(yes, library)
    }

    /// What the SONGS file actions moved (`Some` where to) or deleted since the last call, oldest first, for the
    /// open song's file to follow ([`ProjectFiles::path_moved`](crate::project_files::ProjectFiles::path_moved)).
    pub fn take_moves(&mut self) -> Vec<(std::path::PathBuf, Option<std::path::PathBuf>)> {
        self.songs.take_moves()
    }

    /// SONGS on the root's folder that holds the render `file` (`My Tracks`), `file` current: the render message's
    /// `Open My Tracks` (#72). The caller opens the menu on SONGS.
    pub fn show_render(&mut self, file: &std::path::Path, library: &dyn SongLibrary) {
        self.songs.show_render(file, library);
    }

    /// Paints the menu over `ui`'s rect (the screen) and handles its input. `library` feeds the SONGS tab (whose file
    /// actions change it), `project` the PROJECT tab, and `settings` the SETTINGS tab (the tab's state and the
    /// settings it edits). Returns what the user asked for this frame.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        library: &mut dyn SongLibrary,
        project: &mut ProjectInfo,
        settings: (&mut SettingsTab, &mut Settings),
    ) -> Option<MainMenuAction> {
        let m = cx.m;
        let c = &cx.theme.colors;
        let screen = ui.max_rect();
        let id = Id::new("main_menu");
        let l = shell_layout_w(screen, m, settings.1.menu_width);
        // The opening slide: the panel is drawn shifted right by trunc(u⁴·W) device px while the screen dims to
        // α 0.6·(1 − u⁴); a tab change slides the page in again. Only the drawing moves: the touch areas are at rest
        // from the first frame, and the handlers never check the animation.
        let ctx = ui.ctx().clone();
        let (n, page_n) = (
            anim::elapsed(&ctx, id),
            anim::elapsed(&ctx, id.with(("page", self.tab as u8))),
        );
        let ease = |t| anim::menu_slide(t).powi(4);
        let shift = |t| (ease(t) * l.panel.width() * m.ppp()).trunc() / m.ppp();
        // The page counts from the menu's opening, or from its tab's change since.
        let page_dx = if page_n < n { shift(page_n) } else { 0.0 };
        let dx = shift(n);
        if dx > 0.0 || page_dx > 0.0 || ease(n) > 0.0 {
            ctx.request_repaint();
        }
        // Modal: everything left of the panel closes it ([`Self::panel`]), and undo and redo wait.
        crate::ui::modal_shown(&ctx);
        // The theme creator leaves the app undimmed: it shows the theme being made.
        let dim = match self.tab {
            Tab::ThemeCreator => 0.0,
            _ => anim::DIM_ALPHA * (1.0 - ease(n)),
        };
        (ui.painter()).rect_filled(screen, 0.0, anim::dim(c.background.to_color32(), dim));
        let slide = |x: f32| TSTransform::from_translation(vec2(x, 0.0));
        ui.with_visual_transform(slide(dx), |ui| {
            self.panel(ui, cx, &l, id, page_dx, library, project, settings)
        })
        .inner
    }

    /// The panel laid out at rest in `l`, its page drawn `page_dx` right of its rest (the tab change's slide).
    #[allow(clippy::too_many_arguments)]
    fn panel(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        l: &ShellLayout,
        id: Id,
        page_dx: f32,
        library: &mut dyn SongLibrary,
        project: &mut ProjectInfo,
        settings: (&mut SettingsTab, &mut Settings),
    ) -> Option<MainMenuAction> {
        let m = cx.m;
        let c = &cx.theme.colors;
        let text = c.text.to_color32();
        let screen = ui.max_rect();
        let mut action = None;

        // Everything left of the panel closes the menu; the panel itself swallows what its widgets do not take.
        let outside = screen.with_max_x(l.panel.left());
        if ui
            .interact(outside, id.with("outside"), Sense::click_and_drag())
            .clicked()
        {
            action = Some(MainMenuAction::Close);
        }
        ui.interact(l.panel, id.with("panel"), Sense::click_and_drag());
        // The sheet's left edge is a drag handle (a floating sheet only: a full-screen panel has no edge
        // to pull): pulling it widens or narrows the drawer, and the width is kept in the settings. The
        // strip is interacted after the panel's swallow and before its pages, so a drag that starts on
        // the edge is the drawer's own, and the pages' widgets still win where they overlap it.
        let edge_id = id.with("edge");
        let floating = l.panel.left() > screen.left();
        if floating {
            let strip = Rect::from_x_y_ranges(
                l.panel.left() - m.u(EDGE_REACH)..=l.panel.left() + m.u(EDGE_REACH),
                l.panel.y_range(),
            );
            let edge = crate::ui::focus::interact(ui, strip, edge_id, Sense::click_and_drag())
                .on_hover_cursor(eframe::egui::CursorIcon::ResizeHorizontal);
            if edge.drag_started() {
                ui.data_mut(|d| d.insert_temp(edge_id, settings.1.menu_width));
            }
            if edge.dragged() {
                let start = ui
                    .data(|d| d.get_temp::<f32>(edge_id))
                    .unwrap_or(settings.1.menu_width);
                let total = edge.total_drag_delta().unwrap_or_default();
                settings.1.menu_width = (start - total.x / m.u(1.0)).clamp(MENU_W_MIN, MENU_W_MAX);
            }
            if edge.drag_stopped() {
                ui.data_mut(|d| d.remove_temp::<f32>(edge_id));
            }
        }
        // Panel fills: the sheet's body is `menuFill`; the header (1.75 U) is `moduleFill`, its top
        // corners rounded to the sheet's; the tab row is `menuFill` too, so it has none of its own. Over
        // the body, one glass frame (border and top highlight, no fill of its own), and the drag grip: a
        // short pill centred on the sheet's left edge.
        let radius = m.u(SHEET_RADIUS);
        ui.painter()
            .rect_filled(l.panel, radius, c.menu_fill.to_color32());
        let header = Rect::from_x_y_ranges(l.panel.x_range(), l.header.y_range());
        let r8 = radius.round().clamp(0.0, 255.0) as u8;
        ui.painter().rect_filled(
            header,
            CornerRadius {
                nw: r8,
                ne: r8,
                sw: 0,
                se: 0,
            },
            c.module_fill.to_color32(),
        );
        crate::ui::glass::paint_glass_frame(ui.painter(), l.panel, radius, c);
        if floating {
            let grip = Rect::from_center_size(
                pos2(l.panel.left(), l.panel.center().y),
                vec2(m.t() * 1.5, m.u(2.0)),
            );
            ui.painter()
                .rect_filled(grip, grip.width() / 2.0, text.gamma_multiply(0.35));
        }

        // Header: `Help` in a 2 U cell at the left, the close X in one at the right, and between them, centred as a
        // group, the logo, our name and the version. The header itself is no button.
        let cell =
            |left: f32| Rect::from_x_y_ranges(left..=left + m.u(HEADER_CELL), header.y_range());
        let (help, close) = (cell(header.left()), cell(header.right() - m.u(HEADER_CELL)));
        // `Help`: plain text, opening the Help menu.
        text_label(
            ui,
            cx,
            help,
            "Help",
            FontSize::Pt10,
            Align2::CENTER_CENTER,
            text,
        );
        if crate::ui::focus::interact(ui, help, id.with("Help"), Sense::click()).clicked() {
            self.help_menu = Some(help.center());
        }
        let surface = (c.module_fill.to_color32(), 0.375);
        if close_x(ui, cx, id.with("close"), close, surface, CLOSE_ICON).clicked() {
            action = Some(MainMenuAction::Close);
        }
        self.title(
            ui,
            cx,
            header.with_min_x(help.right()).with_max_x(close.left()),
        );
        if let Some(at) = self.help_menu {
            let picked = help_menu(ui.ctx(), cx, id.with("help_menu"), at);
            if picked.close {
                self.help_menu = None;
            }
            action = picked.selected.map(|i| match i {
                0 => MainMenuAction::WhatsNew,
                i => MainMenuAction::OpenLink(HELP_LINKS[i - 1].1.into()),
            });
        }

        // The tab row is a glass segmented control (see `segmented_control`): a glass platter across
        // the panel with a sliding glass indicator pill under the selected tab's label. The menu's
        // chrome is browser text: the `Browser font:` setting's face.
        self.segmented_control(ui, cx, &l, id);

        // The active tab.
        let page = TSTransform::from_translation(vec2(page_dx, 0.0));
        let tab_action = ui
            .with_visual_transform(page, |ui| match self.tab {
                Tab::Songs => {
                    // Its sort is the stored `SongBrowserOrdering`, and a pick from its menu is stored there.
                    let (_, settings) = settings;
                    self.songs.set_sort(settings.song_ordering());
                    let action = self.songs.show(ui, cx, l.content, library);
                    settings.song_browser_ordering = self.songs.sort.id();
                    action
                }
                Tab::Project => self.project.show(ui, cx, l.content, project),
                Tab::Settings => {
                    let (tab, settings) = settings;
                    // The page: the panel's width, not the content's inset ones (the column is 2 U in from its sides).
                    let page = l
                        .content
                        .with_min_x(l.panel.left())
                        .with_max_x(l.panel.right());
                    tab.creator_unsaved = self.creator.unsaved(settings);
                    tab.show(ui, cx, page, settings);
                    if tab.take_creator() {
                        self.creator.open(cx.theme, settings);
                        self.tab = Tab::ThemeCreator;
                    }
                    let restore = tab.take_restore_demos();
                    (tab.take_reveal().map(MainMenuAction::Reveal))
                        .or(restore.then_some(MainMenuAction::RestoreDemoSongs))
                }
                Tab::ThemeCreator => {
                    let (tab, settings) = settings;
                    (self.creator).show(ui, cx, l.content, settings, &tab.user_themes)
                }
                #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
                Tab::Updates => self.updates.show(ui, cx, l.content, settings.1),
                #[cfg(any(target_arch = "wasm32", target_os = "ios"))]
                Tab::Updates => None,
            })
            .inner;
        action = tab_action.or(action);
        // After the tabs: an open popup takes Escape first; in SONGS' browser it hides the search bar, else stops
        // select mode, before it closes the menu.
        if crate::ui::close_pressed(ui.ctx())
            && !(self.tab == Tab::Songs && self.songs.escape(ui.ctx()))
        {
            action = Some(MainMenuAction::Close);
        }
        action
    }

    /// The tab row as a glass segmented control (the repo's `GlassSegmentedControl`): a glass platter
    /// across the panel with a sliding glass indicator pill under the selected tab's label. The pill
    /// springs between segments with the iOS jelly (stretch while travelling, squish on landing); a drag
    /// moves it 1:1 and the release snaps to the nearest segment. The selected label is magnified 1.16×
    /// inside the lens; the unselected ones are `text` at 60 %. The menu's chrome is browser text.
    fn segmented_control(&mut self, ui: &mut Ui, cx: &UiCtx, l: &ShellLayout, id: Id) {
        let m = cx.m;
        let c = &cx.theme.colors;
        let text = c.text.to_color32();
        let n = Tab::ALL.len();
        let control = Rect::from_center_size(
            l.tabs.center(),
            vec2(l.panel.width() - 2.0 * m.u(PAD), m.u(SEGMENTED_H)),
        );
        // The tab the pill sits under: SETTINGS while the theme creator shows (it has no cell).
        let shown = |tab: Tab| match tab {
            Tab::ThemeCreator => Tab::Settings,
            tab => tab,
        };
        let selected = Tab::ALL
            .iter()
            .position(|&t| t == shown(self.tab))
            .unwrap_or(0);
        let seg_w = control.width() / n as f32;
        let pad = m.t();
        let cid = id.with("segmented");
        let ctx = ui.ctx();
        let response = crate::ui::focus::interact(ui, control, cid, Sense::click_and_drag());
        // A drag's anchor: the pointer's x and the pill's lead where the drag started. The anchor is
        // taken from the frame before, so a drag that starts mid-flight grabs the pill where it is (its
        // presentation value), not where it is headed.
        let drag_key = cid.with("drag");
        if response.drag_started() {
            let at = response.interact_pointer_pos().unwrap_or(control.center());
            let anchor_lead = ctx
                .data(|d| d.get_temp::<f32>(cid.with("lead now")))
                .unwrap_or(selected as f32);
            ctx.data_mut(|d| d.insert_temp(drag_key, Some((at.x, anchor_lead))));
        }
        let drag = ctx
            .data(|d| d.get_temp::<Option<(f32, f32)>>(drag_key))
            .flatten();
        let dragging = drag.is_some() && response.is_pointer_button_down_on();
        // A tap selects the segment under the pointer; a drag's release snaps to the nearest segment
        // from the pill's last position (the repo's projected-momentum snap is simplified to the
        // nearest segment). Both update the tab before the springs below run, so the pill heads
        // straight for the new segment.
        if response.clicked() {
            if let Some(at) = response.interact_pointer_pos() {
                let seg = ((at.x - control.left()) / seg_w).floor() as i32;
                let seg = seg.clamp(0, (n - 1) as i32) as usize;
                if seg != selected {
                    self.tab = Tab::ALL[seg];
                }
            }
        }
        if response.drag_stopped() {
            let lead_now = ctx
                .data(|d| d.get_temp::<f32>(cid.with("lead now")))
                .unwrap_or(selected as f32);
            let seg = lead_now.round().clamp(0.0, (n - 1) as f32) as usize;
            if seg != selected {
                self.tab = Tab::ALL[seg];
            }
        }
        if response.drag_stopped() || response.clicked() {
            ctx.data_mut(|d| d.insert_temp(drag_key, None::<(f32, f32)>));
        }
        let selected = Tab::ALL
            .iter()
            .position(|&t| t == shown(self.tab))
            .unwrap_or(0);
        // The pill's lead: a drag moves it 1:1 from its anchor (rubber-banded past the ends); otherwise
        // it springs to the selected segment.
        let target = if dragging {
            let (anchor_x, anchor_lead) = drag.unwrap();
            let at = response.interact_pointer_pos().unwrap_or(control.center());
            rubber_band(anchor_lead + (at.x - anchor_x) / seg_w, 0.0, (n - 1) as f32)
        } else {
            selected as f32
        };
        let (stiffness, damping) = if dragging {
            (SEGMENTED_DRAG_STIFFNESS, SEGMENTED_DRAG_DAMPING)
        } else {
            (SEGMENTED_SPRING_STIFFNESS, SEGMENTED_SPRING_DAMPING)
        };
        let lead = crate::ui::anim::spring_with(ctx, cid.with("lead"), target, stiffness, damping);
        ctx.data_mut(|d| d.insert_temp(cid.with("lead now"), lead));
        // The trailing edge chases the same target slowly, so it lags the lead and squishes on landing.
        let trail = crate::ui::anim::spring_with(
            ctx,
            cid.with("trail"),
            target,
            SEGMENTED_TRAIL_STIFFNESS,
            SEGMENTED_TRAIL_DAMPING,
        );
        // The travel direction: where the pill is headed (the last travel, once it has settled).
        let mut direction = ctx
            .data(|d| d.get_temp::<f32>(cid.with("direction")))
            .unwrap_or(1.0);
        if (target - lead).abs() > 0.01 {
            direction = if target > lead { 1.0 } else { -1.0 };
            ctx.data_mut(|d| d.insert_temp(cid.with("direction"), direction));
        }
        let travelling = (target - lead).abs() > 0.05;
        // The travel stretch: it rises while the pill travels and relaxes once it has settled.
        let stretch = crate::ui::anim::spring_with(
            ctx,
            cid.with("stretch"),
            if travelling {
                direction * crate::ui::anim::JELLY_TRAVEL_STRETCH
            } else {
                0.0
            },
            SEGMENTED_SPRING_STIFFNESS,
            SEGMENTED_SPRING_DAMPING,
        );
        let flatten = if travelling {
            crate::ui::anim::JELLY_TRAVEL_FLATTEN
        } else {
            0.0
        };
        // The lift (the glass bloom): up while pressed, dragged or travelling, down when it rests.
        let lift = crate::ui::anim::press_lift_with(
            ctx,
            cid.with("lift"),
            response.is_pointer_button_down_on() || travelling,
            SEGMENTED_SPRING_STIFFNESS,
            SEGMENTED_SPRING_DAMPING,
        );
        let (scale_x, scale_y, offset_x) =
            crate::ui::anim::jelly(lead, trail, n, direction, dragging, stretch, flatten);
        // The platter: the glass capsule across the panel (the repo's container layer, thickness 30).
        let painter = ui.painter();
        crate::ui::glass_gpu::paint_gpu_glass_rect(
            painter,
            control,
            control.height() / 2.0,
            c,
            crate::ui::glass_gpu::PLATTER_THICKNESS,
            0.0,
        );
        // A segment under the mouse lights faintly, as the old tab row's cells did.
        if let Some(at) = response.hover_pos() {
            let seg = ((at.x - control.left()) / seg_w).floor() as i32;
            if (0..n as i32).contains(&seg) {
                let hover = Rect::from_x_y_ranges(
                    control.left() + seg as f32 * seg_w..=control.left() + (seg + 1) as f32 * seg_w,
                    control.y_range(),
                );
                painter.rect_filled(
                    hover,
                    hover.height() / 2.0,
                    text.gamma_multiply(TAB_HOVER_ALPHA),
                );
            }
        }
        // The indicator pill: the selected segment's cell, padded by the hairline, stretched and
        // flattened by the jelly while it travels and expanded past the cell while it travels (the
        // repo's 12 px / 8 px overshoot). The jelly pins its leading edge at the track's ends; the
        // expansion is clamped back inside the platter so the pill never pokes past its ends.
        let rest = Rect::from_x_y_ranges(
            control.left() + lead * seg_w + pad..=control.left() + (lead + 1.0) * seg_w - pad,
            control.top() + pad..=control.bottom() - pad,
        );
        let expanded = rest.expand2(vec2(
            if travelling {
                m.u(SEGMENTED_EXPAND_X)
            } else {
                0.0
            },
            if travelling {
                m.u(SEGMENTED_EXPAND_Y)
            } else {
                0.0
            },
        ));
        let size = expanded.size();
        let mut pill = Rect::from_center_size(
            expanded.center() + vec2(offset_x * expanded.width(), 0.0),
            vec2(size.x * scale_x, size.y * scale_y),
        );
        let inner = control.shrink(pad);
        if pill.left() < inner.left() {
            pill = pill.translate(vec2(inner.left() - pill.left(), 0.0));
        }
        if pill.right() > inner.right() {
            pill = pill.translate(vec2(inner.right() - pill.right(), 0.0));
        }
        crate::ui::glass_gpu::paint_gpu_glass_rect(
            painter,
            pill,
            pill.height() / 2.0,
            c,
            crate::ui::glass_gpu::INDICATOR_THICKNESS,
            lift,
        );
        // The labels sit crisp on top of the glass (as the user's prototype's `#tabsLayer` does): the
        // magnified one is the segment the pill is over while dragging, else the selected one; the
        // unselected ones are `text` at 60 %. The magnification follows the pill's position, not a
        // smooth lens refraction (that would need the labels inside the shader's pass).
        let magnified = if dragging {
            lead.round().clamp(0.0, (n - 1) as f32) as usize
        } else {
            selected
        };
        for (i, tab) in Tab::ALL.into_iter().enumerate() {
            let label = Rect::from_x_y_ranges(
                control.left() + i as f32 * seg_w..=control.left() + (i + 1) as f32 * seg_w,
                control.y_range(),
            );
            let label = label.shrink2(vec2(m.u(GAP), 0.0));
            let (font, color) = if i == magnified {
                (
                    m.font_id_browser_pt(SEGMENTED_LABEL_PT * SEGMENTED_LENS_MAG),
                    text,
                )
            } else {
                (
                    m.font_id_browser_pt(SEGMENTED_LABEL_PT),
                    text.gamma_multiply(0.6),
                )
            };
            truncated(
                painter,
                label,
                Align2::CENTER_CENTER,
                tab.label(),
                font,
                color,
                TAB_TAIL_K,
            );
        }
    }
}

/// Rubber-band: `x` past its `[lo, hi]` bounds moves at a fraction of the pointer's speed, so the pill
/// resists being dragged off the track (the repo's overdrag resistance, simplified to a fixed ratio).
fn rubber_band(x: f32, lo: f32, hi: f32) -> f32 {
    const RESISTANCE: f32 = 0.3;
    if x < lo {
        lo + (x - lo) * RESISTANCE
    } else if x > hi {
        hi + (x - hi) * RESISTANCE
    } else {
        x
    }
}

impl MainMenu {
    /// The header's centred group in `room` (between the two cells): the logo (a header-high square), 5 px, our name
    /// in the largest size from 18 pt down to 8 pt that leaves room for the rest, 0.25 U, then the version in 8 pt at
    /// α 0.6 on the name's baseline.
    fn title(&self, ui: &Ui, cx: &UiCtx, room: Rect) {
        let m = cx.m;
        let text = cx.theme.colors.text.to_color32();
        let painter = ui.painter();
        let layout = |s: &str, pt: f32, color| {
            painter.layout_no_wrap(s.to_owned(), m.font_id_browser_pt(pt), color)
        };
        let version = layout(&version(), FontSize::Pt8.points(), text.gamma_multiply(0.6));
        let logo = room.height();
        let gaps = 5.0 / m.ppp() + m.u(GAP);
        let fixed = logo + gaps + version.size().x;
        let name = (8..=18)
            .rev()
            .map(|pt| layout(APP_NAME, pt as f32, text))
            .find(|g| fixed + g.size().x <= room.width())
            .unwrap_or_else(|| layout(APP_NAME, 8.0, text));
        let left = room.center().x - (fixed + name.size().x) / 2.0;
        let square = Rect::from_min_size(pos2(left, room.top()), vec2(logo, logo));
        draw_icon(painter, square, IconId::AppLogo, text, 1.0, m);
        let x = square.right() + 5.0 / m.ppp();
        let top = room.center().y - name.size().y / 2.0;
        // The version's baseline on the name's.
        let baseline =
            |g: &eframe::egui::Galley| (g.rows[0].row.glyphs.first()).map_or(0.0, |gl| gl.pos.y);
        let version_top = top + baseline(&name) - baseline(&version);
        let name_w = name.size().x;
        painter.galley(pos2(x, top), name, text);
        painter.galley(pos2(x + name_w + m.u(GAP), version_top), version, text);
    }
}

/// How a circle button is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CircleStyle {
    /// A dark glass disc (`moduleFill` ground under glass) with `text` ink.
    Light,
    /// A `text` ring with `text` ink.
    Outline,
    /// A dark glass disc with `text` ink, its touch area the `hit` box where it has one: PROJECT's
    /// `Detach`, `Hide` and `Reset`.
    Rimmed,
}

/// A round button with a short label or an icon.
struct Circle<'a> {
    id: Id,
    center: Pos2,
    diameter: f32,
    label: &'a str,
    /// Drawn instead of the label.
    icon: Option<IconId>,
    font: FontSize,
    style: CircleStyle,
    /// Disabled: no input, drawn at [`DISABLED_ALPHA`] (only the ink, on its glass disc).
    enabled: bool,
    /// The touch area, a square this many points across (a [`CircleStyle::Rimmed`] button's box), instead of the
    /// disc's own.
    hit: Option<f32>,
}

impl<'a> Circle<'a> {
    /// A light circle with a `FontSize::Pt8` label.
    fn new(id: Id, center: Pos2, diameter: f32, label: &'a str) -> Self {
        Self {
            id,
            center,
            diameter,
            label,
            icon: None,
            font: FontSize::Pt8,
            style: CircleStyle::Light,
            enabled: true,
            hit: None,
        }
    }
}

/// Draws `c` and returns whether it was clicked (on the disc).
fn circle_button(ui: &mut Ui, cx: &UiCtx, c: &Circle) -> bool {
    let m = cx.m;
    let colors = &cx.theme.colors;
    let text = colors.text.to_color32();
    let dim = |color: Color32| {
        if c.enabled {
            color
        } else {
            color.gamma_multiply(DISABLED_ALPHA)
        }
    };
    // The filled styles are dark glass now: a `moduleFill` ground disc (which keeps the hover lightening
    // of `filled_circle_button` and its boxed kin) with the glass treatment over it, and `text` ink.
    let glass = |ui: &Ui| {
        crate::ui::glass::paint_glass_disc(ui.painter(), c.center, c.diameter / 2.0, colors);
    };
    let (response, ink) = match c.style {
        CircleStyle::Light => {
            let response = filled_circle_button(
                ui,
                c.id,
                c.center,
                c.diameter,
                colors.module_fill.to_color32(),
            );
            glass(ui);
            (response, dim(text))
        }
        CircleStyle::Rimmed => {
            let module_fill = colors.module_fill.to_color32();
            if let Some(hit) = c.hit {
                let response =
                    boxed_circle_button(ui, c.id, c.center, c.diameter, hit, module_fill);
                glass(ui);
                let rect = Rect::from_center_size(c.center, vec2(c.diameter, c.diameter));
                text_label(
                    ui,
                    cx,
                    rect,
                    c.label,
                    c.font,
                    Align2::CENTER_CENTER,
                    dim(text),
                );
                return c.enabled && response.clicked();
            }
            let response = filled_circle_button(ui, c.id, c.center, c.diameter, module_fill);
            glass(ui);
            (response, dim(text))
        }
        CircleStyle::Outline => {
            let ink = dim(text);
            (
                outline_circle_button(ui, c.id, c.center, c.diameter, ink, m),
                ink,
            )
        }
    };
    let rect = response.rect();
    match c.icon {
        Some(icon) => draw_icon(ui.painter(), rect, icon, ink, 0.6, m),
        None => text_label(ui, cx, rect, c.label, c.font, Align2::CENTER_CENTER, ink),
    }
    c.enabled && response.clicked()
}

/// A light rectangular button: a `text` rect with a `menuFill` `FontSize::Pt10` label, dimmed and inert when
/// disabled. Returns whether it was clicked.
pub(crate) fn light_button(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    label: &str,
    enabled: bool,
) -> bool {
    let colors = &cx.theme.colors;
    let mut b = Button::new(id, rect, label, false, colors);
    if !enabled {
        b.text_on = b.text_on.gamma_multiply(DISABLED_ALPHA);
        b.disabled = true;
    }
    button(ui, cx, &b, true).clicked()
}

/// A dark (`background`) one-line text field filling `rect`, in `text` at `FontSize::Pt10`, with `hint` dimmed while
/// it is empty. `edit` brings the text, id, limits and whether it is interactive.
pub(crate) fn text_field(
    ui: &mut Ui,
    cx: &UiCtx,
    rect: Rect,
    hint: &str,
    edit: TextEdit,
) -> Response {
    let m = cx.m;
    let colors = &cx.theme.colors;
    let text = colors.text.to_color32();
    ui.painter()
        .rect_filled(rect, 0.0, colors.background.to_color32());
    let edit = edit
        .frame(false)
        .font(m.font_id_browser(FontSize::Pt10))
        .text_color(text)
        .hint_text(RichText::new(hint).color(text.gamma_multiply(HINT_ALPHA)))
        .margin(vec2(m.u(GAP), 0.0))
        .vertical_align(Align::Center)
        .desired_width(f32::INFINITY);
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.selection.bg_fill = text.gamma_multiply(HINT_ALPHA);
        v.selection.stroke.color = text;
        v.text_cursor.stroke.color = text;
        ui.put(rect, edit)
    })
    .inner
}

/// Applies this frame's touch and wheel over `area` to `offset` (points scrolled up), for `content_h` points of
/// content, by the pixel, as the mixer's row scrolls ([`Scroller`], whose state `kinetic` keeps): a drag moves it 1:1
/// once out of the 0.5 U calm zone, a fifth past either end, and its release flings it or springs it back; the wheel
/// moves it by egui's smoothed delta, within `0..=max(0, content_h - area_h)`. Widgets in the area that sense clicks
/// only let drags through to it. Returns it snapped to whole device pixels for painting.
pub(crate) fn scroll(
    ui: &mut Ui,
    id: Id,
    u: f32,
    kinetic: &mut Scroller,
    area: Rect,
    content_h: f32,
    offset: &mut f32,
) -> f32 {
    let mut axes = [
        Axis::OFF,
        Axis {
            pos: f64::from(*offset),
            zoom: 1.0,
            range: [0.0, f64::from(content_h)],
            zoom_range: [1.0; 2],
            view: area.y_range(),
        },
    ];
    let zones = Zones {
        touch: [Rect::NOTHING, area],
        ..Zones::NONE
    };
    kinetic.update(ui, id, u, &zones, &mut axes, Default::default());
    let wheel = ui.input(|i| i.smooth_scroll_delta.y);
    if wheel != 0.0 && ui.rect_contains_pointer(area) {
        let y = &mut axes[Y];
        y.pos = (y.pos - f64::from(wheel)).clamp(y.range[0], y.max());
    }
    *offset = axes[Y].pos as f32;
    let ppp = ui.ctx().pixels_per_point();
    (*offset * ppp).round() / ppp
}

#[cfg(test)]
mod tests;
