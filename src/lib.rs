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
    self, ClientHost, CommandEvent, Flow, Hooks, Identifier, Ingredient, PackType, RecipeRule,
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

/// The concrete member ids a loaded ingredient carries: its full candidate
/// set (`Ingredient::items`, expanded from a tag at recipe load) unioned
/// with its display order (`Ingredient::order`). The pure runtime picks
/// each tag slot's representative (first sorted member) from this list.
fn ingredient_members(ingredient: &Ingredient) -> Vec<String> {
    let mut members: Vec<String> = ingredient.items.iter().cloned().collect();
    for id in &ingredient.order {
        if !members.contains(id) {
            members.push(id.clone());
        }
    }
    members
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

/// A registry reference resolved through its registry file: the winning
/// `trim_pattern/<path>.json` data-stack bytes (`Host::resource`, the same
/// read `ResourceManager.getResource` answers for server data) carry the
/// pattern's description and decal. Any unreadable, unparseable or
/// decal-less file leaves the bare reference, whose pane reports
/// `decal=unknown` rather than inventing a flag.
fn resolved_reference(host: &dyn ClientHost, id: &str) -> runtime::LoadedPattern {
    let fallback = runtime::LoadedPattern::reference(id.to_owned());
    let Some(resource_id) = runtime::trim_pattern_resource_id(id) else {
        return fallback;
    };
    let Some(identifier) = Identifier::parse(&resource_id).ok() else {
        return fallback;
    };
    let Some(bytes) = host.resource(PackType::ServerData, &identifier) else {
        return fallback;
    };
    let Ok(value) = mod_api::serde_json::from_slice::<mod_api::serde_json::Value>(&bytes) else {
        return fallback;
    };
    let Some(decal) = value
        .get("decal")
        .and_then(mod_api::serde_json::Value::as_bool)
    else {
        return fallback;
    };
    let description = value
        .get("description")
        .map(mod_api::serde_json::Value::to_string)
        .unwrap_or_default();
    fallback.with_registry_value(description, decal)
}

/// A loaded recipe's trim pattern as a pure record: an inline definition
/// carries its asset id, description and decal from the recipe; a registry
/// reference is resolved through its registry file when one is readable
/// (see notes §20), else it carries only its id.
fn loaded_pattern(pattern: &RecipeTrimPattern, host: &dyn ClientHost) -> runtime::LoadedPattern {
    match pattern {
        RecipeTrimPattern::Reference(id) => resolved_reference(host, id),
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
/// Usable text width inside the panel: 380 - 2*10 = 360.
const INNER_WIDTH: f32 = PANEL_WIDTH - 2.0 * PANEL_PAD;
const PANEL_TOP: f32 = 8.0;
const PANEL_BOTTOM_MARGIN: f32 = 8.0;
const TITLE_HEIGHT: f32 = 18.0;
/// Paragraph line pitch: 10 px (vanilla's font lines are 9) so the wrapped
/// detail/status paragraphs leave room for rows plus the icon strip at the
/// 240 GUI px height (measured in the icons slice gate).
const LINE_HEIGHT: f32 = 10.0;
const ROW_HEIGHT: f32 = 13.0;
const MAX_VISIBLE_ROWS: usize = 6;
const BUTTON_WIDTH: f32 = 104.0;
const BUTTON_HEIGHT: f32 = 22.0;
const BUTTON_GAP: f32 = 8.0;

/// Opaque, so the chat HUD behind the screen cannot show through the panel.
const PANEL_COLOUR: u32 = 0xFF_12_14_18;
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
            let detail = loaded_pattern(pattern, host);
            records.push(
                runtime::LoadedTrim::new(
                    slot_label(&recipe.json, "template", template),
                    slot_label(&recipe.json, "base", base),
                    slot_label(&recipe.json, "addition", addition),
                    detail.asset_id.clone(),
                    detail,
                )
                .with_slot_members(ingredient_members(base), ingredient_members(addition)),
            );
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

    /// The mod's own screen draws nothing by itself: the frame, the wrapped
    /// detail/status paragraphs, the scrolled row window and the four item
    /// previews are painted here. Layout rules (notes §14): the panel is
    /// 380x(h-16) GUI px centred at the top; detail/status labels wrap by
    /// measured width to the 360 px inner width; rows are single lines
    /// clipped to a measured prefix and scrolled so the selection stays in
    /// the visible window; and a scissor clip over the whole frame is pushed
    /// after the panel fill and popped at the end, so no draw from this hook
    /// call can land outside the frame. The long-label widgets keep their
    /// full labels for `ctl ui` and their rects track the paragraphs drawn
    /// here. Every widget is painted through `widget_button` — the pin's
    /// `ctl ui` lists only the widgets the last frame drew — and the
    /// detail/status button sprites are then painted over with the panel
    /// fill and replaced by the wrapped paragraph lines, so no scrolling
    /// button label is ever visible.
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !self.is_open(host) {
            return;
        }
        let pane = self.pane();
        let draw = &mut *event.draw;
        let [width, height] = draw.size();
        let panel_w = PANEL_WIDTH.min(width.max(0.0));
        let frame = [
            ((width - panel_w) / 2.0).floor().max(0.0),
            PANEL_TOP.min(height.max(0.0)),
            panel_w,
            (height - PANEL_TOP - PANEL_BOTTOM_MARGIN).max(0.0),
        ];
        let inner_w = INNER_WIDTH.min((frame[2] - 2.0 * PANEL_PAD).max(0.0));
        let inner_x = frame[0] + PANEL_PAD;

        // Measure first (the state lock is free here): wrapping decides how
        // many rows fit, and the row window follows the selection.
        let detail_lines = runtime::wrap_label(&pane, inner_w, |s| draw.text_width(s));
        let (status, selected_index, has_any, selected_icons) = {
            let state = self.state();
            (
                state.viewer.status_line(),
                state.viewer.selected_index(),
                !state.viewer.is_empty(),
                state.viewer.selected_icon_ids().cloned(),
            )
        };
        let status_lines = runtime::wrap_label(&status, inner_w, |s| draw.text_width(s));
        let mut cursor = frame[1] + PANEL_PAD + TITLE_HEIGHT + 6.0 + BUTTON_HEIGHT + 6.0;
        cursor += detail_lines.len() as f32 * LINE_HEIGHT + 4.0;
        cursor += status_lines.len() as f32 * LINE_HEIGHT + 6.0;
        let rows_bottom = frame[1] + frame[3] - PANEL_PAD;
        // The icon strip reserves its band at the inner-area bottom; rows
        // fit above it (pure rule in `runtime::icon_layout`).
        let layout = runtime::icon_layout(
            inner_x,
            cursor,
            rows_bottom,
            ROW_HEIGHT,
            MAX_VISIBLE_ROWS,
            has_any,
        );
        let visible = layout.visible_rows;
        let icon_strip = layout.strip;
        let (row_start, _row_end, rows) = {
            let state = self.state();
            let (start, end) = state.viewer.row_window(visible);
            (
                start,
                end,
                (start..end)
                    .map(|i| state.viewer.row(i))
                    .collect::<Vec<String>>(),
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

        draw.fill(frame, PANEL_COLOUR);
        if draw.push_clip(frame).is_err() {
            return;
        }

        let mut y = frame[1] + PANEL_PAD;
        let title_rect = [inner_x, y, inner_w, TITLE_HEIGHT];
        if let Some(button) = widgets.button_mut(*title) {
            button.rect = title_rect;
        }
        // Drawn through widget_button like every button on this screen: the
        // pin's `ctl ui` lists the widgets the last frame drew, so a widget
        // that is only laid out (rect set, never drawn) is invisible to it.
        let _ = draw.widget_button(
            title_rect,
            &Text::literal("Smithing Trim Viewer"),
            true,
            false,
        );
        y += TITLE_HEIGHT + 6.0;

        let arrow_total = 2.0 * BUTTON_WIDTH + BUTTON_GAP;
        let arrow_start = frame[0] + (frame[2] - arrow_total) / 2.0;
        let prev_rect = [arrow_start, y, BUTTON_WIDTH, BUTTON_HEIGHT];
        let next_rect = [
            arrow_start + BUTTON_WIDTH + BUTTON_GAP,
            y,
            BUTTON_WIDTH,
            BUTTON_HEIGHT,
        ];
        if let Some(button) = widgets.button_mut(*prev) {
            button.rect = prev_rect;
        }
        if let Some(button) = widgets.button_mut(*next) {
            button.rect = next_rect;
        }
        let mouse = event.screen.mouse;
        let over = |rect: [f32; 4]| {
            mouse[0] >= rect[0]
                && mouse[0] < rect[0] + rect[2]
                && mouse[1] >= rect[1]
                && mouse[1] < rect[1] + rect[3]
        };
        let focused = widgets.focused();
        let _ = draw.widget_button(
            prev_rect,
            &Text::literal("< Previous"),
            true,
            focused == Some(*prev) || over(prev_rect),
        );
        let _ = draw.widget_button(
            next_rect,
            &Text::literal("Next >"),
            true,
            focused == Some(*next) || over(next_rect),
        );
        y += BUTTON_HEIGHT + 6.0;

        let detail_rect = [inner_x, y, inner_w, detail_lines.len() as f32 * LINE_HEIGHT];
        if let Some(button) = widgets.button_mut(*detail_id) {
            button.rect = detail_rect;
            button.label = Text::literal(pane.clone());
        }
        // Register the widget for `ctl ui`, then paint the paragraph over
        // its scrolling label: the wrapped lines below are the drawn form.
        let _ = draw.widget_button(detail_rect, &Text::literal(pane.clone()), true, false);
        draw.fill(detail_rect, PANEL_COLOUR);
        for (index, line) in detail_lines.iter().enumerate() {
            draw.text(
                line,
                [inner_x, y + index as f32 * LINE_HEIGHT],
                LABEL_COLOUR,
                false,
            );
        }
        y += detail_lines.len() as f32 * LINE_HEIGHT + 4.0;

        let status_rect = [inner_x, y, inner_w, status_lines.len() as f32 * LINE_HEIGHT];
        if let Some(button) = widgets.button_mut(*status_id) {
            button.rect = status_rect;
            button.label = Text::literal(status.clone());
        }
        let _ = draw.widget_button(status_rect, &Text::literal(status.clone()), true, false);
        draw.fill(status_rect, PANEL_COLOUR);
        for (index, line) in status_lines.iter().enumerate() {
            draw.text(
                line,
                [inner_x, y + index as f32 * LINE_HEIGHT],
                MUTED_COLOUR,
                false,
            );
        }
        y += status_lines.len() as f32 * LINE_HEIGHT + 6.0;

        if !has_any {
            let line = runtime::clip_label("No smithing trim recipes are loaded", inner_w, |s| {
                draw.text_width(s)
            });
            draw.text(&line, [inner_x, y], MUTED_COLOUR, false);
        }
        for (offset, row) in rows.iter().enumerate() {
            let index = row_start + offset;
            let line = runtime::clip_label(row, inner_w, |s| draw.text_width(s));
            draw.text(
                &line,
                [inner_x, y + offset as f32 * ROW_HEIGHT],
                if index == selected_index {
                    ACTIVE_COLOUR
                } else {
                    LABEL_COLOUR
                },
                false,
            );
        }
        if let (Some(icons), Some(strip)) = (selected_icons.as_ref(), icon_strip) {
            // Inside the frame clip pushed above: `DrawContext::item` draws
            // an item's icon at 16 GUI px in a slot (`host/draw.rs:74-76`),
            // resolved by `Host::item_key` (`host/items.rs:22`). The cells
            // carry the pure runtime's resolved ids in
            // template/base/material/result order: a tag slot draws its
            // representative member (first sorted concrete member of the
            // loaded ingredient), a concrete slot draws itself, and an
            // empty/unknown tag leaves its cell empty.
            for (index, id) in icons.iter().enumerate() {
                let Some(id) = id else {
                    continue;
                };
                if let Some(cell) = runtime::icon_cell(strip, index)
                    && let Some(key) = Identifier::parse(id)
                        .ok()
                        .and_then(|identifier| host.item_key(&identifier))
                {
                    draw.item(key, [cell[0], cell[1]], runtime::ICON_SIZE);
                }
            }
        }
        let _ = draw.pop_clip();
    }
}
