//! The top slot: the menus, the mode strip, the document buttons and the command search.

use std::borrow::Cow;

use craft::behavior::{DisplayOrder, IconId, ItemSource, SelectionChange};
use craft::keymap::CommandRef;
use craft::ui::bars::{Bar, BarKind};
use craft::ui::buttons::IconButton;
use craft::ui::contract::{Bind, CollectionEvent, Props as _, Show as _, ShowCollection as _, ShowContainer as _};
use craft::ui::display::Divider;
use craft::ui::layout_components::Row;
use craft::ui::menu::HelpEntry;
use craft::ui::patterns::panels::{CommandPalette, PaletteFace};
use craft::ui::tabs::{Tab, TabKind, TabStrip};

use pdfcraft_engine::catalog::{Availability, TOOL_GROUPS};

use crate::{Mode, PdfCraftApp};

/// The modes the strip offers. Read is a View command, not a tab.
const MODES: [(Mode, &str); 4] = [(Mode::AllTools, "All tools"), (Mode::Edit, "Edit"), (Mode::Convert, "Convert"), (Mode::Sign, "E-Sign")];

/// The mode labels, keyed by position.
struct ModeTabs;

impl DisplayOrder<usize> for ModeTabs {
    fn len(&self) -> usize {
        MODES.len()
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < MODES.len()).then_some(*key)
    }

    fn text(&self, at: usize) -> Option<Cow<'_, str>> {
        MODES.get(at).map(|(_, label)| Cow::Borrowed(tl!(*label)))
    }
}

impl ItemSource<usize> for ModeTabs {}

/// Draw the menus and the mode strip at the start, and the command search and the document buttons at the end of the
/// bar (MGRC-PDF 0.4.1). The search opens in place: its results drop down under the field, and a click anywhere else
/// closes it. Only a window too narrow for the field falls back to the search icon and the centred palette.
pub(super) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let hidden = app.hidden_interface();
    let menus = app.native_menu.is_none() && !hidden.menubar;
    let ctx = ui.ctx().clone();
    // The menus' width in the last pass: the menus are members of the bar (so they share its line with the modes), and
    // the room left after them decides the search's face before the bar lays them out.
    let menus_width_id = egui::Id::unique("mgrc-mode-bar-menus-width");
    let menus_width = if menus { ctx.data(|d| d.get_temp::<f32>(menus_width_id)).unwrap_or(0.0) } else { 0.0 };
    // The bar's middle and the menus' height in the last pass. The menu titles are shorter than the search field that
    // sets the bar's height, so they are dropped to sit on the bar's middle, as the mode tabs and the buttons do.
    let bar_middle_id = egui::Id::unique("mgrc-mode-bar-middle");
    let menus_height_id = egui::Id::unique("mgrc-mode-bar-menus-height");
    let bar_middle = ctx.data(|d| d.get_temp::<f32>(bar_middle_id));
    let menus_height = ctx.data(|d| d.get_temp::<f32>(menus_height_id));
    let room = ui.available_width() - menus_width;
    // Production replaces the search field with its icon when the field cannot keep its minimum width.
    let compact_search = room < 140.0 + 116.0;
    // Below room for the current mode, the search icon and the three document buttons, the buttons give way
    // (their commands stay in the menus and on their shortcuts) so the search never lands on the strip.
    let document_buttons = room >= 200.0;
    // What the search lists. The in-place field opens on the click in the same pass, so its list must be ready
    // whenever the field is shown, not only once it is already open: a pass that opens it over an empty list keeps
    // that empty list (the rows are cached by the query), and the dropdown showed nothing until the user typed.
    let in_place_field = !hidden.toolbar && !compact_search;
    let entries = if app.palette_open || in_place_field { palette_entries(app, &ctx) } else { Vec::new() };
    // A tab shows its tools panel. With the panel closed, no tab is selected, so the
    // framework can select the same workspace again by pointer, keyboard, or accessibility.
    let shown = MODES.iter().position(|(mode, _)| app.left_open() && *mode == app.mode);
    // The in-place palette's open state, borrowed by the bar's trailing group while the body borrows the app.
    let mut palette_open = app.palette_open;
    let bar = Bar::new(tl!("Modes"), BarKind::Tool)
        .trailing(|ui, _| {
            if hidden.toolbar {
                return;
            }
            if compact_search {
                IconButton::command(IconId::new("search"), "view.palette").label(tl!("Find tools and commands")).show(ui);
            } else {
                CommandPalette::new(tl!("Find tools and commands"), &entries, Bind::bound(&mut palette_open))
                    .face(PaletteFace::InPlace)
                    .placeholder(tl!("Find tools and commands"))
                    .show(ui);
            }
            // The document buttons at the right edge, set apart from the search.
            if document_buttons {
                Divider::vertical().show(ui);
                IconButton::command(IconId::new("info"), "file.properties").show(ui);
                IconButton::command(IconId::new("save"), "file.save").show(ui);
                IconButton::command(IconId::new("printer"), "print.dialog").show(ui);
            }
        })
        .show(ui, |ui, _| {
            if menus {
                let top = ui.cursor().min.y;
                let drop = match (bar_middle, menus_height) {
                    (Some(middle), Some(height)) => (middle - height / 2.0 - top).max(0.0),
                    _ => 0.0,
                };
                let shown = ui.vertical(|ui| {
                    ui.add_space(drop);
                    let start = ui.cursor().min.y;
                    Row::new().show(ui, |ui, _| app.menu_bar_ui(ui));
                    ui.min_rect().max.y - start
                });
                let width = shown.response.rect.width();
                let height = shown.inner;
                ctx.data_mut(|d| {
                    d.insert_temp(menus_width_id, width);
                    d.insert_temp(menus_height_id, height);
                });
                if !hidden.toolbar {
                    // A rule between the menus and the modes.
                    Divider::vertical().show(ui);
                }
            }
            if hidden.toolbar {
                return;
            }
            // The bar lays its parts out along an unbounded row, so the strip takes its natural length (16.3).
            let strip = TabStrip::new(tl!("Modes")).kind(TabKind::Text).natural_height(true);
            let strip = match shown {
                Some(at) => strip.shown(at),
                None => strip,
            };
            let out =
                strip.show_items(ui, &ModeTabs, &mut |key, _| Tab::new(tl!(MODES[*key % MODES.len()].1)).text_role(craft::theme::TypeRole::Label));
            for event in out.response.events {
                if let CollectionEvent::Selection(SelectionChange::Set(keys)) = event
                    && let Some((mode, _)) = keys.last().and_then(|at| MODES.get(*at))
                {
                    app.switch_mode(ui.ctx(), *mode, true);
                }
            }
        });
    ctx.data_mut(|d| d.insert_temp(bar_middle_id, bar.response.rect.center().y));
    app.palette_open = palette_open;
    // A window too narrow for the search field, or a hidden toolbar (Ctrl+K still works): the centred palette.
    if (compact_search || hidden.toolbar) && app.palette_open {
        CommandPalette::new(tl!("Find tools and commands"), &entries, Bind::bound(&mut app.palette_open)).show(ui);
    }
}

/// What the palette searches: the menus' commands, each ready tool group, and the catalogue items
/// that are not commands of their own.
fn palette_entries(app: &PdfCraftApp, ctx: &egui::Context) -> Vec<HelpEntry> {
    let mut entries = app.menu_bar(ctx).help_entries(crate::menus::shell_target(ctx), &crate::menus::layout_options());
    for group in TOOL_GROUPS {
        if group.availability == Availability::Ready {
            let select = CommandRef::with_params("tool.group", serde_json::json!({ "group": group.id }));
            entries.push(HelpEntry::new(select, tl!(group.label)).with_path([tl!("Tool")]));
        }
        for section in group.sections {
            for item in section.items {
                if item.availability == Availability::Ready && pdfcraft_engine::commands::command(item.command).is_none() {
                    entries.push(HelpEntry::new(item.command, tl!(item.label)).with_path([tl!(group.label)]));
                }
            }
        }
    }
    entries
}
