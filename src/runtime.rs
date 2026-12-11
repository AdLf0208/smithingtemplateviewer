//! Pure logic for the Smithing Trim Viewer.
//!
//! The artefact is a client recipe-viewer category: it gathers vanilla
//! `minecraft:smithing_trim` recipes and shows, for each template, which material
//! and base armour produce which trimmed result. Everything that can be decided
//! without the game lives here: the parsed recipe record, the ordering and
//! de-duplication, the selection cycle and the strings the parsed readouts print.
//! No `mod_api` type appears in this module — that is what keeps it unit-testable
//! with `cargo test` alone.

/// The mod's identity, also its resource namespace and command name.
pub const MOD_ID: &str = "smithingtemplateviewer";

/// The translation key of an inline description in its JSON data form, if any.
pub fn translated_key(description: &str) -> Option<&str> {
    const KEY: &str = "\"translate\"";
    let at = description.find(KEY)?;
    let rest = &description[at + KEY.len()..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn capitalized_tail(id: &str) -> String {
    let tail = id.rsplit([':', '.', '/']).next().unwrap_or(id);
    let mut chars = tail.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => tail.to_owned(),
    }
}

/// The `ServerData` resource name of a trim pattern's registry-value file:
/// a reference id's namespace and path under its `trim_pattern/` folder
/// (`minecraft:bolt` reads `minecraft:trim_pattern/bolt.json`). An id with
/// no namespace or no path names no file.
#[must_use]
pub fn trim_pattern_resource_id(pattern_id: &str) -> Option<String> {
    let (namespace, path) = pattern_id.split_once(':')?;
    if namespace.is_empty() || path.is_empty() {
        return None;
    }
    Some(format!("{namespace}:trim_pattern/{path}.json"))
}

/// The expanded detail pane over a loaded pattern: every parsed id, the
/// base -> result preview, the pattern name and the decal flag when the
/// loaded data carries one (`unknown` for a registry reference whose
/// registry file was not readable at load).
#[must_use]
pub fn detail_pane_loaded(entry: &TrimEntry, detail: &LoadedPattern) -> String {
    let decal = match detail.decal {
        Some(flag) => flag.to_string(),
        None => "unknown".to_owned(),
    };
    format!(
        "template={} base={} material={} pattern={} result={} preview={}->{} name={} decal={}",
        entry.template,
        entry.base,
        entry.material,
        entry.pattern,
        entry.result,
        entry.base,
        entry.result,
        detail.name(),
        decal
    )
}

/// Word-wraps `text` so every line measures at most `max_width` under
/// `measure` (GUI pixels in the glue, a fixed per-character width in tests).
/// Words are kept whole when they fit; a word wider than `max_width` is
/// hard-broken at measured prefixes. Runs of whitespace collapse to the
/// single spaces between words. Empty text wraps to one empty line.
#[must_use]
pub fn wrap_label(text: &str, max_width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    if !max_width.is_finite() || max_width <= 0.0 {
        return vec![text.to_owned()];
    }
    // Tokens that each fit: whole words, or measured chunks of a word that
    // is wider than the panel on its own (a long id has no spaces to break at).
    let mut tokens: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let mut rest = word;
        while measure(rest) > max_width {
            let at = fitting_prefix(rest, max_width, &measure);
            tokens.push(rest[..at].to_owned());
            rest = &rest[at..];
        }
        tokens.push(rest.to_owned());
    }
    let mut lines: Vec<String> = Vec::new();
    for token in tokens {
        if let Some(line) = lines
            .last_mut()
            .filter(|line: &&mut String| measure(&format!("{line} {token}")) <= max_width)
        {
            line.push(' ');
            line.push_str(&token);
        } else {
            lines.push(token);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// The byte length of the longest prefix of `text` measuring at most
/// `max_width` under `measure`, always at least one char so callers make
/// progress even when a single glyph measures wider than the limit.
fn fitting_prefix(text: &str, max_width: f32, measure: &impl Fn(&str) -> f32) -> usize {
    let mut best = text.chars().next().map_or(0, char::len_utf8);
    for (at, _) in text.char_indices().skip(1) {
        if measure(&text[..at]) <= max_width {
            best = at;
        } else {
            break;
        }
    }
    // The whole string may fit even though every shorter prefix was tested.
    if measure(text) <= max_width {
        return text.len();
    }
    best
}

/// The longest prefix of `text` measuring at most `max_width` under
/// `measure`, on a char boundary — the single-line row rule: a row is drawn
/// clipped to the panel, never past it.
#[must_use]
pub fn clip_label(text: &str, max_width: f32, measure: impl Fn(&str) -> f32) -> String {
    if !max_width.is_finite() || max_width <= 0.0 {
        return String::new();
    }
    if measure(text) <= max_width {
        return text.to_owned();
    }
    text[..fitting_prefix(text, max_width, &measure)].to_owned()
}

/// The first row of the visible window when `selected` of `total` rows must
/// stay on screen inside `visible` rows: the window only starts scrolling
/// once the selection passes its last row, and it clamps so the window
/// never starts before the first row or past the last full window.
#[must_use]
pub const fn scroll_offset(selected: usize, total: usize, visible: usize) -> usize {
    if visible == 0 || total <= visible {
        return 0;
    }
    let start = selected.saturating_sub(visible - 1);
    let last = total - visible;
    if start > last { last } else { start }
}

/// Icon preview strip: 16 GUI px cells (`DrawContext::item` draws 16 in a
/// slot) at a 20 px pitch, bottom-anchored inside the panel's inner area.
pub const ICON_SIZE: f32 = 16.0;
/// Horizontal pitch between icon cells in the strip.
pub const ICON_PITCH: f32 = 20.0;
/// Vertical gap kept between the last visible row and the icon strip.
pub const ICON_GAP: f32 = 4.0;
/// How many ids the strip previews: template, base, material, result.
pub const ICON_COUNT: usize = 4;

/// The icon strip layout for one frame: the strip rect (`[x, y, w, h]` in GUI
/// pixels) when there is room for it below `rows_y`, and how many rows fit
/// above it inside `area_bottom`. The strip is anchored to `area_bottom`
/// (the panel bottom minus its pad), so its rect is known before any text is
/// measured; rows give way to it, never the reverse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconLayout {
    pub strip: Option<[f32; 4]>,
    pub visible_rows: usize,
}

/// Computes [`IconLayout`] for a frame whose rows start at `rows_y` and whose
/// inner area ends at `area_bottom`. With no selected entry there is no
/// strip and rows use the whole area; when the strip would start above
/// `rows_y` there is no room for it and rows use the whole area minus the
/// usual height (clamped at zero).
#[must_use]
pub fn icon_layout(
    inner_x: f32,
    rows_y: f32,
    area_bottom: f32,
    row_height: f32,
    max_rows: usize,
    has_entry: bool,
) -> IconLayout {
    let width = (ICON_COUNT - 1) as f32 * ICON_PITCH + ICON_SIZE;
    let strip_y = area_bottom - ICON_SIZE;
    let strip = if has_entry && strip_y >= rows_y && row_height > 0.0 {
        Some([inner_x, strip_y, width, ICON_SIZE])
    } else {
        None
    };
    let rows_limit = match strip {
        Some(rect) => rect[1] - ICON_GAP,
        None => area_bottom,
    };
    let visible_rows = if row_height > 0.0 && rows_limit > rows_y {
        (((rows_limit - rows_y) / row_height).floor() as usize).min(max_rows)
    } else {
        0
    };
    IconLayout {
        strip,
        visible_rows,
    }
}

/// The rect of icon cell `index` inside `strip`, or `None` past the last cell.
#[must_use]
pub const fn icon_cell(strip: [f32; 4], index: usize) -> Option<[f32; 4]> {
    if index >= ICON_COUNT {
        return None;
    }
    Some([
        strip[0] + index as f32 * ICON_PITCH,
        strip[1],
        ICON_SIZE,
        ICON_SIZE,
    ])
}

/// The concrete item id a strip cell draws for one slot: a tag slot
/// (`#minecraft:trimmable_armor`) draws its representative member — the first
/// sorted concrete member of the injected membership list — a concrete slot
/// draws itself, and an empty or unknown tag (no concrete members) draws
/// nothing. Membership comes from the loaded recipe's `Ingredient`
/// (`items`/`order`, expanded at load), never from an embedded table.
#[must_use]
pub fn representative_id(label: &str, members: &[String]) -> Option<String> {
    if label.is_empty() {
        return None;
    }
    if !label.starts_with('#') {
        return Some(label.to_owned());
    }
    members
        .iter()
        .filter(|member| !member.is_empty() && !member.starts_with('#'))
        .min()
        .cloned()
}

/// The four strip-cell ids for one entry, in template/base/material/result
/// order: the template represents itself, base and result share the base
/// slot's membership (a trim's result item id is its base), and material
/// uses its own membership. Each cell is `None` when its slot has no
/// concrete representative, so the cell stays empty.
#[must_use]
pub fn icon_ids(
    entry: &TrimEntry,
    base_members: &[String],
    material_members: &[String],
) -> [Option<String>; ICON_COUNT] {
    [
        representative_id(&entry.template, &[]),
        representative_id(&entry.base, base_members),
        representative_id(&entry.material, material_members),
        representative_id(&entry.result, base_members),
    ]
}

/// One smithing trim recipe reduced to the five ids the viewer displays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrimEntry {
    /// The smithing template item id (the `#template` field in the artefact).
    pub template: String,
    /// The base armour item id (the `#base` field).
    pub base: String,
    /// The trim material item id (the `#addition` field).
    pub material: String,
    /// The trim pattern id (`SmithingTrimPattern`).
    pub pattern: String,
    /// The trimmed result item id.
    pub result: String,
}

impl TrimEntry {
    /// Builds a record from the five parsed ids.
    pub fn new(
        template: impl Into<String>,
        base: impl Into<String>,
        material: impl Into<String>,
        pattern: impl Into<String>,
        result: impl Into<String>,
    ) -> Self {
        Self {
            template: template.into(),
            base: base.into(),
            material: material.into(),
            pattern: pattern.into(),
            result: result.into(),
        }
    }
}

/// A trim pattern as loaded from the player's game data: either the inline
/// definition a recipe carries, or a registry reference. A reference the
/// glue resolved through its registry file (`with_registry_value`, the
/// winning `trim_pattern/<path>.json` data) carries that file's description
/// and decal; an unresolved reference derives its name from its id and
/// keeps `decal` `None` (`decal=unknown` in the pane).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedPattern {
    pub asset_id: String,
    pub description: String,
    pub decal: Option<bool>,
}

impl LoadedPattern {
    /// A registry-reference pattern (`RecipeTrimPattern::Reference`).
    pub fn reference(asset_id: impl Into<String>) -> Self {
        Self {
            asset_id: asset_id.into(),
            description: String::new(),
            decal: None,
        }
    }

    /// Attaches a registry value read for a reference pattern (its
    /// description in JSON data form and its decal flag).
    pub fn with_registry_value(mut self, description: impl Into<String>, decal: bool) -> Self {
        self.description = description.into();
        self.decal = Some(decal);
        self
    }

    /// An inline pattern definition (`RecipeTrimPattern::Inline`).
    pub fn inline(
        asset_id: impl Into<String>,
        description: impl Into<String>,
        decal: bool,
    ) -> Self {
        Self {
            asset_id: asset_id.into(),
            description: description.into(),
            decal: Some(decal),
        }
    }

    /// The human-readable pattern name: from the inline description's
    /// translate key (`{"translate":"trim.example.wave"}` becomes `Wave`),
    /// or, for a registry reference, from the id's path tail — the same
    /// tail vanilla's `trim_pattern.minecraft.<path>` keys carry.
    pub fn name(&self) -> String {
        match translated_key(&self.description) {
            Some(key) => capitalized_tail(key),
            None => capitalized_tail(&self.asset_id),
        }
    }
}

/// One `minecraft:smithing_trim` recipe as read from the loaded game data,
/// reduced to pure records before any rule runs on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedTrim {
    pub template: String,
    pub base: String,
    pub material: String,
    pub pattern: String,
    pub detail: LoadedPattern,
    /// Concrete member ids of the loaded base ingredient (`Ingredient`
    /// `items`/`order` at load), injected by the glue; empty for records
    /// built without loaded membership.
    pub base_members: Vec<String>,
    /// Concrete member ids of the loaded material ingredient, as above.
    pub material_members: Vec<String>,
}

impl LoadedTrim {
    /// Builds a record from the loaded recipe's parsed fields.
    pub fn new(
        template: impl Into<String>,
        base: impl Into<String>,
        material: impl Into<String>,
        pattern: impl Into<String>,
        detail: LoadedPattern,
    ) -> Self {
        Self {
            template: template.into(),
            base: base.into(),
            material: material.into(),
            pattern: pattern.into(),
            detail,
            base_members: Vec::new(),
            material_members: Vec::new(),
        }
    }

    /// Attaches the loaded ingredients' concrete membership lists, from
    /// which the strip cells' representatives are chosen.
    pub fn with_slot_members(
        mut self,
        base_members: Vec<String>,
        material_members: Vec<String>,
    ) -> Self {
        self.base_members = base_members;
        self.material_members = material_members;
        self
    }

    /// The display record: a trim's result is the base armour with a trim
    /// component, so its item id is the base slot's label.
    pub fn entry(&self) -> TrimEntry {
        TrimEntry::new(
            self.template.clone(),
            self.base.clone(),
            self.material.clone(),
            self.pattern.clone(),
            self.base.clone(),
        )
    }
}

/// The viewer's session state: a sorted, de-duplicated list and a selection.
#[derive(Clone, Debug, Default)]
pub struct Viewer {
    entries: Vec<TrimEntry>,
    patterns: Vec<LoadedPattern>,
    icons: Vec<[Option<String>; ICON_COUNT]>,
    selected: usize,
}

impl Viewer {
    /// Builds a viewer, sorting by template then base then material and dropping
    /// records that describe the same template/base/material/pattern/result.
    pub fn new(mut entries: Vec<TrimEntry>) -> Self {
        entries.sort_by(|a, b| {
            (&a.template, &a.base, &a.material, &a.pattern, &a.result).cmp(&(
                &b.template,
                &b.base,
                &b.material,
                &b.pattern,
                &b.result,
            ))
        });
        entries.dedup_by(|a, b| a == b);
        let icons = entries
            .iter()
            .map(|entry| icon_ids(entry, &[], &[]))
            .collect();
        Self {
            entries,
            patterns: Vec::new(),
            icons,
            selected: 0,
        }
    }

    /// Builds a viewer from records loaded from the game's recipe table,
    /// with the same sort and de-duplication as [`Viewer::new`]; each kept
    /// row retains its loaded pattern detail.
    pub fn from_loaded(records: Vec<LoadedTrim>) -> Self {
        let mut rows: Vec<(TrimEntry, LoadedPattern, [Option<String>; ICON_COUNT])> = records
            .into_iter()
            .map(|r| {
                let detail = r.detail.clone();
                let entry = r.entry();
                let icons = icon_ids(&entry, &r.base_members, &r.material_members);
                (entry, detail, icons)
            })
            .collect();
        rows.sort_by(|a, b| {
            (
                &a.0.template,
                &a.0.base,
                &a.0.material,
                &a.0.pattern,
                &a.0.result,
            )
                .cmp(&(
                    &b.0.template,
                    &b.0.base,
                    &b.0.material,
                    &b.0.pattern,
                    &b.0.result,
                ))
        });
        rows.dedup_by(|a, b| a.0 == b.0);
        let mut entries = Vec::with_capacity(rows.len());
        let mut patterns = Vec::with_capacity(rows.len());
        let mut icons = Vec::with_capacity(rows.len());
        for (entry, detail, row_icons) in rows {
            entries.push(entry);
            patterns.push(detail);
            icons.push(row_icons);
        }
        Self {
            entries,
            patterns,
            icons,
            selected: 0,
        }
    }

    /// The loaded pattern detail of the selected row, if it came from
    /// loaded records.
    pub fn pattern_detail(&self) -> Option<&LoadedPattern> {
        self.patterns.get(self.selected_index())
    }

    /// The strip-cell icon ids of the selected row (template, base,
    /// material, result; `None` cells stay empty), or `None` when the
    /// viewer holds no row.
    pub fn selected_icon_ids(&self) -> Option<&[Option<String>; ICON_COUNT]> {
        self.icons.get(self.selected_index())
    }

    /// How many distinct recipes the viewer lists.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no recipe was loaded.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The zero-based index of the selected row.
    pub fn selected_index(&self) -> usize {
        if self.is_empty() {
            0
        } else {
            self.selected.min(self.len() - 1)
        }
    }

    /// The selected record, or `None` when the list is empty.
    pub fn selected(&self) -> Option<&TrimEntry> {
        self.entries.get(self.selected_index())
    }

    /// Selects the next row, wrapping to the first one.
    pub fn next(&mut self) {
        if !self.is_empty() {
            self.selected = (self.selected_index() + 1) % self.len();
        }
    }

    /// Selects the previous row, wrapping to the last one.
    pub fn prev(&mut self) {
        if !self.is_empty() {
            self.selected = (self.selected_index() + self.len() - 1) % self.len();
        }
    }

    /// A one-line, parsed description of the selected row, used as the widget label.
    pub fn detail(&self) -> String {
        match self.selected() {
            Some(e) => format!(
                "template={} base={} material={} pattern={} result={}",
                e.template, e.base, e.material, e.pattern, e.result
            ),
            None => "template=- base=- material=- pattern=- result=-".to_owned(),
        }
    }

    /// The parsed `status` readout: counts, selection and all five ids.
    pub fn status_line(&self) -> String {
        if self.is_empty() {
            format!("{MOD_ID}: recipes=0 selected=-")
        } else {
            format!(
                "{MOD_ID}: recipes={} selected={}/{} {}",
                self.len(),
                self.selected_index() + 1,
                self.len(),
                self.detail()
            )
        }
    }

    /// The full numbered pane: every row of the catalogue as one line, so the
    /// chat `list` action can print the whole 18-row viewer without a screen.
    pub fn list_pane(&self) -> String {
        (0..self.len())
            .map(|index| self.row(index))
            .collect::<Vec<String>>()
            .join(" | ")
    }

    /// Moves the selection to a zero-based row. Returns false and leaves the
    /// selection untouched when the row does not exist.
    pub fn select(&mut self, index: usize) -> bool {
        if index < self.len() {
            self.selected = index;
            true
        } else {
            false
        }
    }

    /// A numbered row, used when the viewer draws its list.
    pub fn row(&self, index: usize) -> String {
        match self.entries.get(index) {
            Some(e) => format!(
                "{}/{} template={} base={} material={} result={}",
                index + 1,
                self.len(),
                e.template,
                e.base,
                e.material,
                e.result
            ),
            None => format!("{}/{} -", index + 1, self.len()),
        }
    }

    /// The `[start, end)` row window to draw for `visible` rows on screen:
    /// the scroll offset above applied to the current selection.
    pub fn row_window(&self, visible: usize) -> (usize, usize) {
        let total = self.len();
        let start = scroll_offset(self.selected_index(), total, visible);
        (start, (start + visible).min(total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a() -> TrimEntry {
        TrimEntry::new(
            "minecraft:ward_armor_trim_smithing_template",
            "minecraft:diamond_chestplate",
            "minecraft:emerald",
            "minecraft:ward",
            "minecraft:diamond_chestplate",
        )
    }

    fn b() -> TrimEntry {
        TrimEntry::new(
            "minecraft:sentry_armor_trim_smithing_template",
            "minecraft:netherite_helmet",
            "minecraft:iron_ingot",
            "minecraft:sentry",
            "minecraft:netherite_helmet",
        )
    }

    #[test]
    fn empty_viewer_has_no_selection_and_reports_zero() {
        let v = Viewer::new(vec![]);
        assert_eq!(v.len(), 0);
        assert!(v.is_empty());
        assert_eq!(v.selected(), None);
        assert!(v.status_line().contains("recipes=0 selected=-"));
    }

    #[test]
    fn new_sorts_entries_by_template_then_base_and_deduplicates() {
        let v = Viewer::new(vec![a(), b(), a()]);
        assert_eq!(v.len(), 2, "duplicate records are dropped");
        assert_eq!(v.selected(), Some(&b()), "sentry sorts before ward");
    }

    #[test]
    fn next_and_prev_wrap_in_both_directions() {
        let mut v = Viewer::new(vec![a(), b()]);
        assert_eq!(v.selected_index(), 0);
        v.next();
        assert_eq!(v.selected_index(), 1);
        v.next();
        assert_eq!(v.selected_index(), 0, "next wraps to the first row");
        v.prev();
        assert_eq!(v.selected_index(), 1, "prev wraps to the last row");
    }

    #[test]
    fn next_and_prev_on_empty_viewer_are_noops() {
        let mut v = Viewer::new(vec![]);
        v.next();
        v.prev();
        assert_eq!(v.selected_index(), 0);
        assert_eq!(v.selected(), None);
    }

    #[test]
    fn detail_names_all_five_fields_of_the_selected_entry() {
        let v = Viewer::new(vec![b()]);
        let d = v.detail();
        for id in [
            "minecraft:sentry_armor_trim_smithing_template",
            "minecraft:netherite_helmet",
            "minecraft:iron_ingot",
            "minecraft:sentry",
        ] {
            assert!(d.contains(id), "detail {d:?} is missing {id:?}");
        }
    }

    #[test]
    fn status_line_counts_and_indexes_the_selection() {
        let mut v = Viewer::new(vec![a(), b()]);
        let s = v.status_line();
        assert!(s.contains("recipes=2"), "status: {s}");
        assert!(s.contains("selected=1/2"), "status: {s}");
        v.next();
        let s = v.status_line();
        assert!(s.contains("selected=2/2"), "status: {s}");
        assert!(
            s.contains("template=minecraft:ward_armor_trim_smithing_template"),
            "status: {s}"
        );
    }

    #[test]
    fn row_numbers_and_describes_an_entry() {
        let v = Viewer::new(vec![a(), b()]);
        let first = v.row(0);
        assert!(first.contains("1/2"), "row: {first}");
        assert!(first.contains("minecraft:sentry"), "row: {first}");
        let second = v.row(1);
        assert!(second.contains("2/2"), "row: {second}");
        assert!(second.contains("minecraft:ward"), "row: {second}");
    }

    #[test]
    fn trim_entry_new_keeps_the_ids_verbatim() {
        let e = TrimEntry::new("t", "b", "m", "p", "r");
        assert_eq!(
            e,
            TrimEntry {
                template: "t".into(),
                base: "b".into(),
                material: "m".into(),
                pattern: "p".into(),
                result: "r".into(),
            }
        );
    }

    /// The full-list family: the numbered pane names every loaded row.
    #[test]
    fn list_pane_numbers_every_loaded_row() {
        let v = Viewer::from_loaded(vec![loaded_coast(), loaded_wave()]);
        let pane = v.list_pane();
        assert!(
            pane.contains("1/2 template=example:wave_armor_trim_smithing_template"),
            "pane: {pane}"
        );
        assert!(
            pane.contains("2/2 template=minecraft:coast_armor_trim_smithing_template"),
            "pane: {pane}"
        );
        assert_eq!(pane.matches(" template=").count(), 2, "pane: {pane}");
    }

    /// `select` reaches any existing loaded row and refuses one past the end.
    #[test]
    fn select_moves_to_a_row_and_refuses_one_past_the_end() {
        let mut v = Viewer::from_loaded(vec![loaded_coast(), loaded_wave()]);
        assert!(v.select(1), "row 2 exists");
        assert_eq!(v.selected_index(), 1);
        let s = v.status_line();
        assert!(s.contains("selected=2/2"), "status: {s}");
        assert!(s.contains("pattern=minecraft:coast"), "status: {s}");
        assert!(!v.select(2), "row 3 does not exist");
        assert_eq!(v.selected_index(), 1, "a refused select does not move");
    }

    fn loaded_coast() -> LoadedTrim {
        LoadedTrim::new(
            "minecraft:coast_armor_trim_smithing_template",
            "#minecraft:trimmable_armor",
            "#minecraft:trim_materials",
            "minecraft:coast",
            LoadedPattern::reference("minecraft:coast"),
        )
    }

    fn loaded_wave() -> LoadedTrim {
        LoadedTrim::new(
            "example:wave_armor_trim_smithing_template",
            "example:wave_chestplate",
            "minecraft:gold_ingot",
            "example:wave",
            LoadedPattern::inline(
                "example:wave",
                "{\"translate\":\"trim.example.wave\"}",
                true,
            ),
        )
    }

    /// Runtime-loaded records drive the viewer: a pattern the embedded
    /// tables never knew flows through, duplicates drop, order is stable.
    #[test]
    fn loaded_records_flow_through_with_a_new_pattern() {
        let mut v = Viewer::from_loaded(vec![loaded_wave(), loaded_coast(), loaded_coast()]);
        assert_eq!(v.len(), 2, "duplicate loaded records are dropped");
        assert_eq!(
            v.selected().map(|e| e.pattern.as_str()),
            Some("example:wave"),
            "example:wave sorts before minecraft:coast by template id"
        );
        let detail = v.pattern_detail().expect("loaded pattern detail");
        assert_eq!(detail.name(), "Wave");
        assert_eq!(detail.decal, Some(true), "inline decal flows through");
        assert!(v.select(1), "the second loaded row exists");
        let detail = v.pattern_detail().expect("loaded pattern detail");
        assert_eq!(detail.name(), "Coast");
        assert_eq!(detail.decal, None, "a registry reference carries no decal");
        assert!(!v.select(2), "no third row was loaded");
    }

    /// A loaded entry keeps the recipe file's slot labels verbatim and its
    /// result is the base slot, as the smithing_trim rule applies it.
    #[test]
    fn loaded_entries_use_the_records_slot_labels_verbatim() {
        let e = loaded_coast().entry();
        assert_eq!(e.template, "minecraft:coast_armor_trim_smithing_template");
        assert_eq!(e.base, "#minecraft:trimmable_armor");
        assert_eq!(e.material, "#minecraft:trim_materials");
        assert_eq!(e.pattern, "minecraft:coast");
        assert_eq!(e.result, e.base);
        let w = loaded_wave().entry();
        assert_eq!(w.base, "example:wave_chestplate");
        assert_eq!(w.result, w.base);
    }

    /// The detail pane over loaded data: an inline pattern names itself and
    /// keeps its decal; a registry reference names itself from its id and
    /// reports the decal honestly as unknown.
    #[test]
    fn detail_pane_loaded_names_patterns_and_reports_decal_honestly() {
        let wave = loaded_wave();
        let pane = detail_pane_loaded(&wave.entry(), &wave.detail);
        assert!(pane.contains("name=Wave"), "pane: {pane}");
        assert!(pane.contains("decal=true"), "pane: {pane}");
        assert!(
            pane.contains("preview=example:wave_chestplate->example:wave_chestplate"),
            "pane: {pane}"
        );
        let coast = loaded_coast();
        let pane = detail_pane_loaded(&coast.entry(), &coast.detail);
        assert!(pane.contains("name=Coast"), "pane: {pane}");
        assert!(
            pane.contains("decal=unknown"),
            "a registry reference has no readable decal: {pane}"
        );
    }

    /// Trim-registry slice: a reference pattern resolved from its registry
    /// value (the loaded bolt file: description translate key, decal false)
    /// reports that decal instead of unknown, keeps its id, and names
    /// itself from the description; an inline pattern is unchanged.
    #[test]
    fn reference_pattern_resolves_its_registry_value() {
        let bolt_detail = LoadedPattern::reference("minecraft:bolt")
            .with_registry_value("{\"translate\":\"trim_pattern.minecraft.bolt\"}", false);
        assert_eq!(bolt_detail.asset_id, "minecraft:bolt");
        assert_eq!(
            bolt_detail.decal,
            Some(false),
            "the loaded decal flows through"
        );
        assert_eq!(bolt_detail.name(), "Bolt");
        let bolt = LoadedTrim::new(
            "minecraft:bolt_armor_trim_smithing_template",
            "#minecraft:trimmable_armor",
            "#minecraft:trim_materials",
            "minecraft:bolt",
            bolt_detail,
        );
        let pane = detail_pane_loaded(&bolt.entry(), &bolt.detail);
        assert!(pane.contains("name=Bolt decal=false"), "pane: {pane}");
        assert!(!pane.contains("decal=unknown"), "pane: {pane}");
        let wave = loaded_wave();
        let pane = detail_pane_loaded(&wave.entry(), &wave.detail);
        assert!(pane.contains("name=Wave"), "pane: {pane}");
        assert!(
            pane.contains("decal=true"),
            "inline patterns are unchanged: {pane}"
        );
    }

    /// Trim-registry slice: a reference id maps to its `trim_pattern/`
    /// data-file resource name; an id with no namespace or path maps to
    /// nothing (the glue then keeps the unresolved reference).
    #[test]
    fn trim_pattern_resource_id_maps_a_reference_to_its_data_file() {
        assert_eq!(
            trim_pattern_resource_id("minecraft:bolt").as_deref(),
            Some("minecraft:trim_pattern/bolt.json")
        );
        assert_eq!(
            trim_pattern_resource_id("example:foo/bar").as_deref(),
            Some("example:trim_pattern/foo/bar.json")
        );
        assert_eq!(trim_pattern_resource_id(""), None);
        assert_eq!(trim_pattern_resource_id("bolt"), None, "no namespace");
        assert_eq!(trim_pattern_resource_id("minecraft:"), None, "no path");
        assert_eq!(trim_pattern_resource_id(":bolt"), None, "empty namespace");
    }

    /// A fixed 6 px per character measure stands in for the game's font:
    /// 360 GUI px of panel inner width is then exactly 60 characters.
    fn six_px(text: &str) -> f32 {
        text.chars().count() as f32 * 6.0
    }

    /// Layout slice: a long label wraps within the panel width, losslessly.
    #[test]
    fn wrap_label_keeps_every_line_within_the_panel_width() {
        let label = "template=minecraft:wild_armor_trim_smithing_template base=#minecraft:trimmable_armor material=#minecraft:trim_materials pattern=minecraft:wild result=#minecraft:trimmable_armor preview=#minecraft:trimmable_armor->#minecraft:trimmable_armor name=Wild decal=unknown";
        let lines = wrap_label(label, 360.0, six_px);
        assert!(lines.len() >= 3, "the long detail label wraps: {lines:?}");
        for line in &lines {
            assert!(
                six_px(line) <= 360.0,
                "wrapped line is wider than the panel: {line:?}"
            );
        }
        // The preview token alone is wider than 60 synthetic chars, so it
        // hard-breaks; losslessness is asserted on fitting words instead.
        let words = "template=minecraft:wild base=#minecraft:trimmable_armor material=#minecraft:trim_materials pattern=minecraft:wild result=#minecraft:trimmable_armor name=Wild decal=unknown";
        let wrapped = wrap_label(words, 360.0, six_px);
        for line in &wrapped {
            assert!(
                six_px(line) <= 360.0,
                "wrapped line is wider than the panel: {line:?}"
            );
        }
        assert_eq!(
            wrapped.join(" "),
            words,
            "word wrap keeps every word, in order"
        );
    }

    /// Layout slice: a token wider than the panel hard-breaks at measured
    /// prefixes, and the chunks rejoin to the token.
    #[test]
    fn wrap_label_hard_breaks_a_token_wider_than_the_panel() {
        let token = "x".repeat(70);
        let lines = wrap_label(&token, 60.0, six_px);
        assert_eq!(lines.len(), 7, "70 chars at 10 per line: {lines:?}");
        for line in &lines {
            assert!(six_px(line) <= 60.0, "chunk wider than the panel: {line:?}");
        }
        assert_eq!(lines.concat(), token, "hard breaks lose no characters");
        assert_eq!(wrap_label("", 360.0, six_px), vec![String::new()]);
        assert_eq!(wrap_label("short", 360.0, six_px), vec!["short".to_owned()]);
    }

    /// Layout slice: a row clips to the longest prefix fitting the panel.
    #[test]
    fn clip_label_returns_the_longest_fitting_prefix() {
        let row = "18/18 template=minecraft:wild_armor_trim_smithing_template base=#minecraft:trimmable_armor";
        let clipped = clip_label(row, 360.0, six_px);
        assert!(
            six_px(&clipped) <= 360.0,
            "clipped row too wide: {clipped:?}"
        );
        assert!(
            row.starts_with(&clipped),
            "clip keeps a prefix: {clipped:?}"
        );
        assert_eq!(clipped.chars().count(), 60, "60 chars at 6 px is the panel");
        assert_eq!(clip_label("fits", 360.0, six_px), "fits");
        assert_eq!(clip_label("", 360.0, six_px), "");
    }

    /// Layout slice: the scroll offset keeps the selected row visible and
    /// clamps at both ends of the catalogue.
    #[test]
    fn scroll_offset_keeps_the_selection_visible_and_clamps() {
        for selected in 0..18 {
            let offset = scroll_offset(selected, 18, 5);
            assert!(
                offset <= selected && selected < offset + 5,
                "selected={selected} fell out of the window at offset={offset}"
            );
        }
        assert_eq!(scroll_offset(0, 18, 5), 0, "clamped at the first row");
        assert_eq!(
            scroll_offset(4, 18, 5),
            0,
            "the first window does not scroll"
        );
        assert_eq!(
            scroll_offset(5, 18, 5),
            1,
            "scrolling starts past the window"
        );
        assert_eq!(
            scroll_offset(17, 18, 5),
            13,
            "clamped at the last full window"
        );
        assert_eq!(
            scroll_offset(99, 18, 5),
            13,
            "past the end clamps to the end"
        );
        assert_eq!(scroll_offset(3, 4, 5), 0, "everything fits: no scroll");
        assert_eq!(scroll_offset(3, 18, 0), 0, "no visible rows: no scroll");
        assert_eq!(scroll_offset(0, 0, 5), 0, "empty catalogue: no scroll");
        assert_eq!(scroll_offset(7, 18, 1), 7, "one visible row follows along");
    }

    /// Icons slice: at 240 GUI px (panel [23,8,380,224], inner area bottom
    /// 222, rows starting at 170 after compact paragraphs) the strip is
    /// bottom-anchored at y=206, 16 px tall, its cells stepping 20 px from
    /// the inner x — and two rows still fit above it.
    #[test]
    fn icon_strip_is_bottom_anchored_inside_the_panel_at_240px() {
        let layout = icon_layout(33.0, 170.0, 222.0, 13.0, 6, true);
        let strip = layout.strip.expect("the strip fits at 240 px");
        assert_eq!(strip, [33.0, 206.0, 76.0, 16.0]);
        assert_eq!(layout.visible_rows, 2, "two rows fit above the strip");
        // Cells: template first, then base, material, result at a 20 px pitch.
        assert_eq!(icon_cell(strip, 0), Some([33.0, 206.0, 16.0, 16.0]));
        assert_eq!(icon_cell(strip, 1), Some([53.0, 206.0, 16.0, 16.0]));
        assert_eq!(icon_cell(strip, 2), Some([73.0, 206.0, 16.0, 16.0]));
        assert_eq!(icon_cell(strip, 3), Some([93.0, 206.0, 16.0, 16.0]));
        assert_eq!(icon_cell(strip, 4), None, "no fifth preview cell");
    }

    /// Icons slice: the strip never enters either outside band. The panel is
    /// x=23..403 and the asserted bands are x=[21,23) and [403,405); the
    /// strip lives at the inner x (33) with its right edge at 109, far from
    /// both, and its bottom is the inner-area bottom inside the panel.
    #[test]
    fn icon_strip_keeps_both_outside_bands_empty() {
        let strip = icon_layout(33.0, 170.0, 222.0, 13.0, 6, true)
            .strip
            .expect("strip");
        assert!(strip[0] >= 33.0, "strip starts at the inner x: {strip:?}");
        assert!(
            strip[0] + strip[2] <= 403.0 - 10.0,
            "strip right edge is inside the panel pad: {strip:?}"
        );
        assert!(
            strip[1] + strip[3] <= 222.0,
            "strip bottom is the inner-area bottom: {strip:?}"
        );
        // Disjoint from both outside bands by construction of the rect.
        assert!(strip[0] >= 23.0 && strip[0] + strip[2] <= 403.0);
    }

    /// Icons slice: no entry means no strip and rows reclaim the full area;
    /// a frame too short for the strip above the rows drops the strip.
    #[test]
    fn icon_layout_without_entry_or_room_gives_rows_the_area() {
        let none = icon_layout(33.0, 170.0, 222.0, 13.0, 6, false);
        assert_eq!(none.strip, None);
        assert_eq!(none.visible_rows, 4, "(222-170)/13 rows with no strip");
        let short = icon_layout(33.0, 210.0, 222.0, 13.0, 6, true);
        assert_eq!(short.strip, None, "strip at 206 would cover the rows");
        assert_eq!(short.visible_rows, 0);
        let tall = icon_layout(33.0, 170.0, 400.0, 13.0, 6, true);
        assert_eq!(tall.strip, Some([33.0, 384.0, 76.0, 16.0]));
        assert_eq!(tall.visible_rows, 6, "row count caps at the maximum");
    }

    /// Layout slice: the row window follows a selection to the last row.
    #[test]
    fn row_window_follows_the_selection_to_the_last_row() {
        let mut v = Viewer::new(vec![a(), b()]);
        assert_eq!(v.row_window(5), (0, 2), "a short catalogue shows every row");
        let mut many = Viewer::from_loaded(
            (0..18)
                .map(|i| {
                    LoadedTrim::new(
                        format!("example:t{i:02}"),
                        "example:base",
                        "example:mat",
                        format!("example:p{i:02}"),
                        LoadedPattern::reference(format!("example:p{i:02}")),
                    )
                })
                .collect(),
        );
        assert_eq!(many.row_window(5), (0, 5));
        assert!(many.select(17));
        assert_eq!(
            many.row_window(5),
            (13, 18),
            "selecting the last row scrolls it into view"
        );
        assert!(many.select(0));
        assert_eq!(many.row_window(5), (0, 5), "back to the first window");
        let _ = &mut v;
    }

    /// Tag-icons slice: a tag slot resolves to its first sorted concrete
    /// member, whatever order the membership list arrived in — the stated
    /// representatives for the loaded 26.3 tags.
    #[test]
    fn representative_picks_the_first_sorted_member_of_a_tag_slot() {
        let armor: Vec<String> = [
            "minecraft:leather_boots",
            "minecraft:chainmail_leggings",
            "#minecraft:foot_armor",
            "minecraft:chainmail_boots",
            "minecraft:copper_boots",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        assert_eq!(
            representative_id("#minecraft:trimmable_armor", &armor),
            Some("minecraft:chainmail_boots".to_owned()),
            "first sorted concrete member wins, nested tag entries ignored"
        );
        let materials: Vec<String> = ["minecraft:gold_ingot", "minecraft:amethyst_shard"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        assert_eq!(
            representative_id("#minecraft:trim_materials", &materials),
            Some("minecraft:amethyst_shard".to_owned())
        );
    }

    /// Tag-icons slice: a concrete slot represents itself (the template
    /// cell is unchanged), and an empty/unknown tag leaves the cell empty.
    #[test]
    fn representative_keeps_concrete_slots_and_leaves_unknown_tags_empty() {
        assert_eq!(
            representative_id("minecraft:bolt_armor_trim_smithing_template", &[]),
            Some("minecraft:bolt_armor_trim_smithing_template".to_owned()),
            "the template cell draws the template itself"
        );
        assert_eq!(representative_id("#minecraft:missing_tag", &[]), None);
        assert_eq!(
            representative_id(
                "#minecraft:nested_only",
                &["#minecraft:foot_armor".to_owned()]
            ),
            None,
            "a membership list with no concrete member resolves to nothing"
        );
        assert_eq!(representative_id("", &[]), None);
    }

    /// Tag-icons slice: the four cells map template/representative-base/
    /// representative-material/result (result shares the base slot), and
    /// the viewer's selected row carries them.
    #[test]
    fn icon_ids_map_all_four_cells_and_follow_the_selection() {
        let coast = loaded_coast().with_slot_members(
            vec![
                "minecraft:leather_boots".to_owned(),
                "minecraft:chainmail_boots".to_owned(),
            ],
            vec![
                "minecraft:gold_ingot".to_owned(),
                "minecraft:amethyst_shard".to_owned(),
            ],
        );
        let mut v = Viewer::from_loaded(vec![loaded_wave(), coast]);
        // example:wave sorts before minecraft:coast; its slots are concrete.
        let wave_icons = v
            .selected_icon_ids()
            .expect("a selected row has icon cells")
            .clone();
        assert_eq!(
            wave_icons,
            [
                Some("example:wave_armor_trim_smithing_template".to_owned()),
                Some("example:wave_chestplate".to_owned()),
                Some("minecraft:gold_ingot".to_owned()),
                Some("example:wave_chestplate".to_owned()),
            ],
            "concrete slots draw themselves, result equals base"
        );
        assert!(v.select(1), "the coast row exists");
        let coast_icons = v
            .selected_icon_ids()
            .expect("a selected row has icon cells")
            .clone();
        assert_eq!(
            coast_icons,
            [
                Some("minecraft:coast_armor_trim_smithing_template".to_owned()),
                Some("minecraft:chainmail_boots".to_owned()),
                Some("minecraft:amethyst_shard".to_owned()),
                Some("minecraft:chainmail_boots".to_owned()),
            ],
            "tag slots draw their stated representatives; template unchanged"
        );
        assert_eq!(
            Viewer::new(vec![]).selected_icon_ids(),
            None,
            "an empty viewer has no icon cells"
        );
    }
}
