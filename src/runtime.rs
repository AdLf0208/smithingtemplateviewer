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

/// The base and material slots of a vanilla `minecraft:smithing_trim` recipe
/// are tags, not single items — this is exactly what the 26.3 recipe files say.
const TRIMMABLE_ARMOUR: &str = "#minecraft:trimmable_armor";
const TRIM_MATERIALS: &str = "#minecraft:trim_materials";

/// The 18 vanilla smithing trim recipes, as `(template, pattern)`, read from
/// `data/minecraft/recipe/*_smithing_trim.json` of the pinned 26.3 resources.
/// The artefact obtains these dynamically through JEI/EMI; the pin's mod API
/// exposes only *custom* recipe types through `recipes_of_type`, so the same
/// vanilla data is carried here instead (see notes.md §4).
pub const VANILLA_TRIMS: &[(&str, &str)] = &[
    (
        "minecraft:bolt_armor_trim_smithing_template",
        "minecraft:bolt",
    ),
    (
        "minecraft:coast_armor_trim_smithing_template",
        "minecraft:coast",
    ),
    (
        "minecraft:dune_armor_trim_smithing_template",
        "minecraft:dune",
    ),
    (
        "minecraft:eye_armor_trim_smithing_template",
        "minecraft:eye",
    ),
    (
        "minecraft:flow_armor_trim_smithing_template",
        "minecraft:flow",
    ),
    (
        "minecraft:host_armor_trim_smithing_template",
        "minecraft:host",
    ),
    (
        "minecraft:raiser_armor_trim_smithing_template",
        "minecraft:raiser",
    ),
    (
        "minecraft:rib_armor_trim_smithing_template",
        "minecraft:rib",
    ),
    (
        "minecraft:sentry_armor_trim_smithing_template",
        "minecraft:sentry",
    ),
    (
        "minecraft:shaper_armor_trim_smithing_template",
        "minecraft:shaper",
    ),
    (
        "minecraft:silence_armor_trim_smithing_template",
        "minecraft:silence",
    ),
    (
        "minecraft:snout_armor_trim_smithing_template",
        "minecraft:snout",
    ),
    (
        "minecraft:spire_armor_trim_smithing_template",
        "minecraft:spire",
    ),
    (
        "minecraft:tide_armor_trim_smithing_template",
        "minecraft:tide",
    ),
    (
        "minecraft:vex_armor_trim_smithing_template",
        "minecraft:vex",
    ),
    (
        "minecraft:ward_armor_trim_smithing_template",
        "minecraft:ward",
    ),
    (
        "minecraft:wayfinder_armor_trim_smithing_template",
        "minecraft:wayfinder",
    ),
    (
        "minecraft:wild_armor_trim_smithing_template",
        "minecraft:wild",
    ),
];

/// Turn the carried vanilla catalogue into the records the viewer draws.
/// A trim's result is the base armour with a trim component, so its item id
/// is the base tag, exactly as the recipe declares it.
pub fn vanilla_entries() -> Vec<TrimEntry> {
    VANILLA_TRIMS
        .iter()
        .map(|(template, pattern)| {
            TrimEntry::new(
                *template,
                TRIMMABLE_ARMOUR,
                TRIM_MATERIALS,
                *pattern,
                TRIMMABLE_ARMOUR,
            )
        })
        .collect()
}

/// The three fields of the pin's `RecipeTrimPattern::Inline { asset_id,
/// description, decal }`, reduced to pure data so the detail-pane rule can be
/// tested without the game. `description` is the text component in its JSON
/// data form, exactly as the pinned 26.3 resources declare it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternDetail<'a> {
    pub asset_id: &'a str,
    pub description: &'a str,
    pub decal: bool,
}

/// The 18 vanilla trim pattern definitions read from
/// `data/minecraft/trim_pattern/*.json` of the pinned 26.3 resources: asset id,
/// description JSON and decal flag. These are the inline values of the carried
/// smithing-trim recipes; the pin exposes them as `RecipeTrimPattern::Inline`.
pub const PATTERN_DETAILS: &[PatternDetail<'static>] = &[
    PatternDetail {
        asset_id: "minecraft:bolt",
        description: "{\"translate\":\"trim_pattern.minecraft.bolt\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:coast",
        description: "{\"translate\":\"trim_pattern.minecraft.coast\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:dune",
        description: "{\"translate\":\"trim_pattern.minecraft.dune\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:eye",
        description: "{\"translate\":\"trim_pattern.minecraft.eye\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:flow",
        description: "{\"translate\":\"trim_pattern.minecraft.flow\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:host",
        description: "{\"translate\":\"trim_pattern.minecraft.host\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:raiser",
        description: "{\"translate\":\"trim_pattern.minecraft.raiser\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:rib",
        description: "{\"translate\":\"trim_pattern.minecraft.rib\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:sentry",
        description: "{\"translate\":\"trim_pattern.minecraft.sentry\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:shaper",
        description: "{\"translate\":\"trim_pattern.minecraft.shaper\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:silence",
        description: "{\"translate\":\"trim_pattern.minecraft.silence\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:snout",
        description: "{\"translate\":\"trim_pattern.minecraft.snout\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:spire",
        description: "{\"translate\":\"trim_pattern.minecraft.spire\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:tide",
        description: "{\"translate\":\"trim_pattern.minecraft.tide\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:vex",
        description: "{\"translate\":\"trim_pattern.minecraft.vex\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:ward",
        description: "{\"translate\":\"trim_pattern.minecraft.ward\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:wayfinder",
        description: "{\"translate\":\"trim_pattern.minecraft.wayfinder\"}",
        decal: false,
    },
    PatternDetail {
        asset_id: "minecraft:wild",
        description: "{\"translate\":\"trim_pattern.minecraft.wild\"}",
        decal: false,
    },
];

/// The inline pattern detail whose asset id equals an entry's pattern id.
pub fn pattern_detail(pattern: &str) -> Option<&'static PatternDetail<'static>> {
    PATTERN_DETAILS.iter().find(|p| p.asset_id == pattern)
}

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

/// The human-readable pattern name from the inline description's translate key:
/// `{"translate":"trim_pattern.minecraft.coast"}` becomes `Coast`.
pub fn pattern_name(detail: &PatternDetail<'_>) -> String {
    let key = translated_key(detail.description).unwrap_or(detail.asset_id);
    let tail = key.rsplit('.').next().unwrap_or(key);
    let mut chars = tail.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => tail.to_owned(),
    }
}

/// The expanded detail pane: every parsed id, the base -> result preview, the
/// pattern's name from its inline description and the inline decal flag.
#[must_use]
pub fn detail_pane(entry: &TrimEntry, detail: &PatternDetail<'_>) -> String {
    format!(
        "template={} base={} material={} pattern={} result={} preview={}->{} name={} decal={}",
        entry.template,
        entry.base,
        entry.material,
        entry.pattern,
        entry.result,
        entry.base,
        entry.result,
        pattern_name(detail),
        detail.decal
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

/// The viewer's session state: a sorted, de-duplicated list and a selection.
#[derive(Clone, Debug, Default)]
pub struct Viewer {
    entries: Vec<TrimEntry>,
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
            selected: 0,
        }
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
    fn vanilla_catalogue_is_the_18_distinct_sorted_trim_recipes() {
        assert_eq!(VANILLA_TRIMS.len(), 18);
        let mut ids: Vec<&str> = VANILLA_TRIMS.iter().map(|(t, _)| *t).collect();
        let sorted = {
            let mut copy = ids.clone();
            copy.sort_unstable();
            copy
        };
        assert_eq!(ids, sorted, "the catalogue is sorted by template id");
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 18, "no template is repeated");
        assert!(VANILLA_TRIMS.iter().all(
            |(t, p)| t.contains("_armor_trim_smithing_template") && p.starts_with("minecraft:")
        ));
    }

    #[test]
    fn vanilla_entries_use_the_recipes_tag_slots() {
        let entries = vanilla_entries();
        assert_eq!(entries.len(), 18);
        assert!(
            entries
                .iter()
                .all(|e| e.base == "#minecraft:trimmable_armor"
                    && e.material == "#minecraft:trim_materials"
                    && e.result == e.base)
        );
        let v = Viewer::new(entries);
        assert_eq!(v.len(), 18);
        assert!(v.detail().contains("minecraft:bolt"), "first row is bolt");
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

    /// The full-list family of slice 0.1.2: the numbered pane names every row.
    #[test]
    fn list_pane_numbers_every_one_of_the_eighteen_rows() {
        let v = Viewer::new(vanilla_entries());
        let pane = v.list_pane();
        assert!(
            pane.contains("1/18 template=minecraft:bolt_armor_trim_smithing_template"),
            "pane: {pane}"
        );
        assert!(
            pane.contains("18/18 template=minecraft:wild_armor_trim_smithing_template"),
            "pane: {pane}"
        );
        assert_eq!(pane.matches(" template=").count(), 18, "pane: {pane}");
    }

    /// `select` reaches any existing row and refuses a row past the end.
    #[test]
    fn select_moves_to_a_row_and_refuses_one_past_the_end() {
        let mut v = Viewer::new(vanilla_entries());
        assert!(v.select(17), "row 18 exists");
        assert_eq!(v.selected_index(), 17);
        let s = v.status_line();
        assert!(s.contains("selected=18/18"), "status: {s}");
        assert!(s.contains("pattern=minecraft:wild"), "status: {s}");
        assert!(!v.select(18), "row 19 does not exist");
        assert_eq!(v.selected_index(), 17, "a refused select does not move");
    }

    /// The detail-pane rule for slice 0.1.1: use the inline pattern's description
    /// and decal flag to name the pattern and show the base -> result preview.
    #[test]
    fn detail_pane_names_the_pattern_and_previews_base_to_result() {
        let v = Viewer::new(vec![TrimEntry::new(
            "minecraft:coast_armor_trim_smithing_template",
            TRIMMABLE_ARMOUR,
            TRIM_MATERIALS,
            "minecraft:coast",
            TRIMMABLE_ARMOUR,
        )]);
        let entry = v.selected().expect("the coast row is selected");
        let detail = pattern_detail("minecraft:coast").expect("coast is a carried pattern");
        let pane = detail_pane(entry, detail);
        assert!(
            pane.contains("minecraft:coast_armor_trim_smithing_template"),
            "pane: {pane}"
        );
        assert!(
            pane.contains("name=Coast"),
            "the inline description names the pattern: {pane}"
        );
        assert!(
            pane.contains("decal=false"),
            "the inline decal flag is shown: {pane}"
        );
        assert!(
            pane.contains("preview=#minecraft:trimmable_armor->#minecraft:trimmable_armor"),
            "the base -> result preview is shown: {pane}"
        );
    }
}
