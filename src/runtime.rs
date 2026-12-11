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

/// The expanded detail pane over a loaded pattern: every parsed id, the
/// base -> result preview, the pattern name and the decal flag when the
/// loaded data carries one (`unknown` for a bare registry reference, whose
/// registry value the pin does not expose to mods).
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
/// definition a recipe carries, or a registry reference whose name derives
/// from its id. `decal` is `None` for a registry reference — the pin exposes
/// no registry-value read for `minecraft:trim_pattern` (see notes §13).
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
        }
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
        Self {
            entries,
            patterns: Vec::new(),
            selected: 0,
        }
    }

    /// Builds a viewer from records loaded from the game's recipe table,
    /// with the same sort and de-duplication as [`Viewer::new`]; each kept
    /// row retains its loaded pattern detail.
    pub fn from_loaded(records: Vec<LoadedTrim>) -> Self {
        let mut rows: Vec<(TrimEntry, LoadedPattern)> = records
            .into_iter()
            .map(|r| {
                let detail = r.detail.clone();
                (r.entry(), detail)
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
        let (entries, patterns) = rows.into_iter().unzip();
        Self {
            entries,
            patterns,
            selected: 0,
        }
    }

    /// The loaded pattern detail of the selected row, if it came from
    /// loaded records.
    pub fn pattern_detail(&self) -> Option<&LoadedPattern> {
        self.patterns.get(self.selected_index())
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
}
