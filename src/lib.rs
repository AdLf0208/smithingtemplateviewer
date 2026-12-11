//! Smithing Template Viewer for Horizon — first slice.
//!
//! The artefact (`smithingtemplateviewer-1.0.4.jar`) is a client-only JEI/EMI
//! recipe-viewer category: it gathers vanilla `minecraft:smithing_trim` recipes
//! and previews which trimmed armour each template produces. Horizon has no JEI
//! or EMI plugin surface, so the viewer is rebuilt as a mod-owned screen whose
//! widgets carry the parsed ids. Every rule lives in [`runtime`] and is
//! unit-tested without the game; this file only reads the host and writes the
//! result back.
pub mod runtime;

use std::sync::{Mutex, MutexGuard};

use mod_api::client::widgets::{Button, Outcome, WidgetId, Widgets};
use mod_api::{
    self, ClientHost, CommandEvent, Flow, Hooks, Identifier, Ingredient, RecipeRule,
    RecipeTrimPattern, ScreenClosingEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent, ScreenRenderPostEvent,
    Tag, Text,
};
use runtime::{MOD_ID, Viewer};

/// The recipe-file kind `recipes_of_type` answers smithing recipes under:
/// both smithing serializers (`minecraft:smithing_transform` and
/// `minecraft:smithing_trim`) report kind `minecraft:smithing`, and the
/// typed `RecipeRule::SmithingTrim` separates the trims.
const SMITHING_KIND: &str = "minecraft:smithing";

/// A slot's label as the loaded recipe file writes it — an item id or a
/// `#tag` — falling back to the parsed ingredient's display order. The file
/// form is what the data pack wrote, so a tag slot stays a tag.
fn slot_label(file: &mod_api::serde_json::Value, key: &str, ingredient: &Ingredient) -> String {
    if let Some(label) = file.get(key).and_then(mod_api::serde_json::Value::as_str) {
        return label.to_owned();
    }
    if let Some(first) = ingredient.order.first() {
        return first.clone();
    }
    ingredient.items.iter().min().cloned().unwrap_or_default()
}

/// An inline pattern's description component in the JSON data form the pure
/// runtime reads: a `{"translate":"..."}` compound keeps its key; a plain
/// string keeps its text.
fn description_json(description: &Tag) -> String {
    match description {
        Tag::Compound(_) => match description.get("translate") {
            Some(Tag::String(key)) => format!("{{\"translate\":\"{}\"}}", key.to_string_lossy()),
            _ => String::new(),
        },
        Tag::String(text) => text.to_string_lossy(),
        _ => String::new(),
    }
}

/// A loaded recipe's trim pattern as a pure record: an inline definition
/// carries its asset id, description and decal from the recipe; a registry
/// reference carries only its id (the pin exposes no trim-pattern registry
/// value read — see notes §13).
fn loaded_pattern(pattern: &RecipeTrimPattern) -> runtime::LoadedPattern {
    match pattern {
        RecipeTrimPattern::Reference(id) => runtime::LoadedPattern::reference(id.clone()),
        RecipeTrimPattern::Inline {
            asset_id,
            description,
            decal,
        } => {
            runtime::LoadedPattern::inline(asset_id.clone(), description_json(description), *decal)
        }
        _ => runtime::LoadedPattern::reference(String::new()),
    }
}

/// GUI constants, all in GUI pixels.
const PANEL_WIDTH: f32 = 380.0;
const PANEL_PAD: f32 = 10.0;
const TITLE_HEIGHT: f32 = 18.0;
const ROW_HEIGHT: f32 = 22.0;
const BUTTON_WIDTH: f32 = 104.0;
const BUTTON_HEIGHT: f32 = 22.0;
const BUTTON_GAP: f32 = 8.0;
const PANEL_TOP_FRACTION: f32 = 0.12;

const PANEL_COLOUR: u32 = 0xF0_12_14_18;
const LABEL_COLOUR: u32 = 0xFF_FF_FF_FF;
const MUTED_COLOUR: u32 = 0xFF_B8_C0_CC;
const ACTIVE_COLOUR: u32 = 0xFF_7F_FF_7F;

/// The widgets of the mod-owned screen. Every one is a button: `ctl ui` reports
/// a button's full label, which is how the parsed ids are read back in game.
struct Screen {
    widgets: Widgets,
    title: WidgetId,
    status: WidgetId,
    detail: WidgetId,
    prev: WidgetId,
    next: WidgetId,
}

/// Session state. `Hooks` takes `&self`, so the viewer lives behind a mutex;
/// every lock covers a few pure calls and cannot poison in practice.
#[derive(Default)]
struct State {
    viewer: Viewer,
    screen: Option<Screen>,
    /// The last widget action, shown by the parsed status readout.
    notice: Option<String>,
}

#[derive(Default)]
struct Mod {
    state: Mutex<State>,
}

impl Mod {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .expect("the viewer state lock is held for a few pure calls")
    }

    fn say(host: &mut dyn ClientHost, line: impl Into<String>) {
        let _ = host.chat_line(Text::literal(line.into()));
    }

    fn is_open(&self, host: &dyn ClientHost) -> bool {
        host.mod_screen() == Some(MOD_ID) && self.state().screen.is_some()
    }

    fn status(&self) -> String {
        let state = self.state();
        let mut line = state.viewer.status_line();
        if let Some(notice) = state.notice.as_deref() {
            line.push_str(" notice=");
            line.push_str(notice);
        }
        line
    }

    /// Load the artefact's family from the player's loaded game data: every
    /// `RecipeRule::SmithingTrim` recipe in force, read through
    /// `recipes_of_type("minecraft:smithing")`. Slot labels come from the
    /// recipe files as loaded; nothing about the catalogue is embedded.
    fn load(&self, host: &dyn ClientHost) {
        let mut records = Vec::new();
        for recipe in host.recipes_of_type(SMITHING_KIND).iter() {
            let Some(RecipeRule::SmithingTrim {
                template,
                base,
                addition,
                pattern,
            }) = &recipe.rule
            else {
                continue;
            };
            let detail = loaded_pattern(pattern);
            records.push(runtime::LoadedTrim::new(
                slot_label(&recipe.json, "template", template),
                slot_label(&recipe.json, "base", base),
                slot_label(&recipe.json, "addition", addition),
                detail.asset_id.clone(),
                detail,
            ));
        }
        self.state().viewer = Viewer::from_loaded(records);
    }

    /// Open the mod-owned viewer over the world.
    fn open(&self, host: &mut dyn ClientHost) {
        if !host.mod_screen_open(MOD_ID) {
            Self::say(host, format!("{MOD_ID}: cannot open the viewer here"));
            return;
        }
        self.load(host);
        let mut widgets = Widgets::new();
        let title =
            widgets.add_button(Button::new([0.0; 4], Text::literal("Smithing Trim Viewer")));
        let status = widgets.add_button(Button::new([0.0; 4], Text::literal("")));
        let detail = widgets.add_button(Button::new([0.0; 4], Text::literal("")));
        let prev = widgets.add_button(Button::new([0.0; 4], Text::literal("< Previous")));
        let next = widgets.add_button(Button::new([0.0; 4], Text::literal("Next >")));
        self.state().screen = Some(Screen {
            widgets,
            title,
            status,
            detail,
            prev,
            next,
        });
        self.rewrite_widgets();
        Self::say(host, self.status());
    }

    /// The expanded detail-pane label for the current selection: the plain ids
    /// plus the loaded pattern's name, decal flag and base -> result preview.
    /// A row without a loaded pattern detail falls back to the plain ids.
    fn pane(&self) -> String {
        let state = self.state();
        let fallback = state.viewer.detail();
        let (Some(entry), Some(detail)) = (
            state.viewer.selected().cloned(),
            state.viewer.pattern_detail().cloned(),
        ) else {
            return fallback;
        };
        runtime::detail_pane_loaded(&entry, &detail)
    }

    /// Rewrite the widget labels from the current selection so `ctl ui` reads
    /// the parsed ids and the expanded detail pane, not a canned string.
    fn rewrite_widgets(&self) {
        let pane = self.pane();
        let status = self.state().viewer.status_line();
        let mut guard = self.state();
        let Some(screen) = guard.screen.as_mut() else {
            return;
        };
        if let Some(button) = screen.widgets.button_mut(screen.detail) {
            button.label = Text::literal(pane);
        }
        if let Some(button) = screen.widgets.button_mut(screen.status) {
            button.label = Text::literal(status);
        }
    }

    /// Step the selection and record the action for the parsed readout.
    fn step(&self, forward: bool) {
        {
            let mut state = self.state();
            if forward {
                state.viewer.next();
            } else {
                state.viewer.prev();
            }
            state.notice = Some(if forward { "next" } else { "prev" }.to_owned());
        }
        self.rewrite_widgets();
    }

    /// Move the selection to a zero-based row; the readout is rewritten so a
    /// chat `select` moves the same parsed label the widgets show.
    fn select(&self, index: usize) -> bool {
        let moved = {
            let mut state = self.state();
            let moved = state.viewer.select(index);
            if moved {
                state.notice = Some("select".to_owned());
            }
            moved
        };
        if moved {
            self.rewrite_widgets();
        }
        moved
    }

    /// A widget press: only the two arrow buttons change the selection.
    fn press(&self, outcome: Outcome) {
        let Outcome::Pressed(pressed) = outcome else {
            return;
        };
        let which = {
            let state = self.state();
            let Some(screen) = state.screen.as_ref() else {
                return;
            };
            if screen.prev == pressed {
                "prev"
            } else if screen.next == pressed {
                "next"
            } else {
                ""
            }
        };
        match which {
            "prev" => self.step(false),
            "next" => self.step(true),
            _ => {}
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// `/smithingtemplateviewer open|close|status|next|prev|help`, sent through
    /// `ctl chat` so the player-chat command hook hears it.
    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let mut words = event.command.split_whitespace();
        if words.next() != Some(MOD_ID) {
            return Flow::Continue;
        }
        let action = words.next().unwrap_or("status").to_owned();
        match action.as_str() {
            "open" => self.open(host),
            "close" => {
                host.mod_screen_close(MOD_ID);
                self.state().screen = None;
                Self::say(host, format!("{MOD_ID}: closed"));
            }
            "status" => Self::say(host, self.status()),
            "next" => {
                self.step(true);
                Self::say(host, self.status());
            }
            "prev" => {
                self.step(false);
                Self::say(host, self.status());
            }
            "reload" => {
                self.load(host);
                self.rewrite_widgets();
                Self::say(host, self.status());
            }
            "list" => {
                let pane = self.state().viewer.list_pane();
                Self::say(host, format!("{MOD_ID}: list {}", pane));
            }
            "select" => match words.next().and_then(|n| n.parse::<usize>().ok()) {
                Some(row) if row >= 1 && self.select(row - 1) => Self::say(host, self.status()),
                Some(_) => Self::say(host, format!("{MOD_ID}: no such row (try /{MOD_ID} list)")),
                None => Self::say(host, format!("{MOD_ID}: select needs a row number")),
            },
            "help" => Self::say(
                host,
                format!("{MOD_ID}: open|close|status|next|prev|list|select <n>|reload|help"),
            ),
            other => Self::say(
                host,
                format!("{MOD_ID}: unknown action {other:?} (try /{MOD_ID} help)"),
            ),
        }
        Flow::Cancel
    }

    fn screen_closing(&self, _: &dyn ClientHost, event: &mut ScreenClosingEvent<'_>) {
        if event.screen.id == "mod" {
            self.state().screen = None;
        }
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if !self.is_open(host) || event.key == "key.keyboard.escape" {
            return Flow::Continue;
        }
        let outcome = {
            let mut state = self.state();
            let Some(screen) = state.screen.as_mut() else {
                return Flow::Continue;
            };
            screen.widgets.key_pressed(host, event.key, event.modifiers)
        };
        self.press(outcome);
        if outcome.handled() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if !self.is_open(host) {
            return Flow::Continue;
        }
        let outcome = {
            let mut state = self.state();
            let Some(screen) = state.screen.as_mut() else {
                return Flow::Continue;
            };
            screen
                .widgets
                .mouse_pressed(host, event.screen.mouse, event.button, event.modifiers)
        };
        self.press(outcome);
        if outcome.handled() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if !self.is_open(host) {
            return Flow::Continue;
        }
        let outcome = {
            let mut state = self.state();
            let Some(screen) = state.screen.as_mut() else {
                return Flow::Continue;
            };
            screen.widgets.mouse_released(event.button)
        };
        if outcome.handled() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// The mod's own screen draws nothing by itself: the frame, the button
    /// labels and the four item previews are painted here.
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !self.is_open(host) {
            return;
        }
        let pane = self.pane();
        let (status, selected, rows, has_any) = {
            let state = self.state();
            (
                state.viewer.status_line(),
                state.viewer.selected().cloned(),
                (0..state.viewer.len().min(6))
                    .map(|i| state.viewer.row(i))
                    .collect::<Vec<String>>(),
                !state.viewer.is_empty(),
            )
        };
        let mut guard = self.state();
        let Some(screen) = guard.screen.as_mut() else {
            return;
        };

        let Screen {
            widgets,
            title,
            status: status_id,
            detail: detail_id,
            prev,
            next,
        } = screen;
        let draw = &mut *event.draw;
        let [width, height] = draw.size();
        let rows_shown = rows.len().max(1);
        let frame = [
            ((width - PANEL_WIDTH) / 2.0).floor().max(0.0),
            (height * PANEL_TOP_FRACTION).floor().max(0.0),
            PANEL_WIDTH,
            PANEL_PAD * 2.0 + TITLE_HEIGHT + BUTTON_HEIGHT * 3.0 + rows_shown as f32 * ROW_HEIGHT,
        ];
        draw.fill(frame, PANEL_COLOUR);

        let button_y = frame[1] + PANEL_PAD + TITLE_HEIGHT;
        let arrow_total = 2.0 * BUTTON_WIDTH + BUTTON_GAP;
        let arrow_start = frame[0] + (frame[2] - arrow_total) / 2.0;
        if let Some(button) = widgets.button_mut(*prev) {
            button.rect = [arrow_start, button_y, BUTTON_WIDTH, BUTTON_HEIGHT];
        }
        if let Some(button) = widgets.button_mut(*next) {
            button.rect = [
                arrow_start + BUTTON_WIDTH + BUTTON_GAP,
                button_y,
                BUTTON_WIDTH,
                BUTTON_HEIGHT,
            ];
        }
        let wide = [
            frame[0] + PANEL_PAD,
            button_y + BUTTON_HEIGHT + BUTTON_GAP,
            frame[2] - PANEL_PAD * 2.0,
            BUTTON_HEIGHT,
        ];
        if let Some(button) = widgets.button_mut(*detail_id) {
            button.rect = wide;
            button.label = Text::literal(pane.clone());
        }
        let status_rect = [
            wide[0],
            wide[1] + BUTTON_HEIGHT + BUTTON_GAP,
            wide[2],
            BUTTON_HEIGHT,
        ];
        if let Some(button) = widgets.button_mut(*status_id) {
            button.rect = status_rect;
            button.label = Text::literal(status.clone());
        }
        if let Some(button) = widgets.button_mut(*title) {
            button.rect = [
                frame[0] + PANEL_PAD,
                frame[1] + PANEL_PAD,
                frame[2] - PANEL_PAD * 2.0,
                TITLE_HEIGHT,
            ];
        }
        if widgets.draw(draw, host, event.screen.mouse).is_err() {
            return;
        }

        let first_row = status_rect[1] + BUTTON_HEIGHT + PANEL_PAD;
        if !has_any {
            draw.text(
                "No smithing trim recipes are loaded",
                [first_row, frame[1] + PANEL_PAD],
                MUTED_COLOUR,
                false,
            );
        }
        for (index, row) in rows.iter().enumerate() {
            draw.text(
                row,
                [frame[0] + PANEL_PAD, first_row + index as f32 * ROW_HEIGHT],
                if selected.as_ref().is_some_and(|e| row.contains(&e.template)) {
                    ACTIVE_COLOUR
                } else {
                    LABEL_COLOUR
                },
                false,
            );
        }
        if let Some(entry) = selected.as_ref() {
            let icon_y = first_row + rows_shown as f32 * ROW_HEIGHT + PANEL_PAD;
            for (index, id) in [&entry.template, &entry.base, &entry.material, &entry.result]
                .into_iter()
                .enumerate()
            {
                if let Some(key) = Identifier::parse(id)
                    .ok()
                    .and_then(|identifier| host.item_key(&identifier))
                {
                    draw.item(
                        key,
                        [frame[0] + PANEL_PAD + index as f32 * 30.0, icon_y],
                        24.0,
                    );
                }
            }
        }
    }
}
