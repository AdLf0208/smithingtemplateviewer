# Smithing Template Viewer — port notes (slice 0.1.0)

**Class client-ui, tier client** (`ports/ledger.csv`, which wins over prose).
Approach from `horizon/docs/modpacks.md` §*Classes/Tiers*: a client-tier mod is
the client interfaces (`ui`, `render`). The artefact is a client-only JEI/EMI
recipe-viewer category with no block, item, recipe or loot data, so the shape is
native Rust + the jar's three locale files, not a content carry.

**Licence MIT, rank 0**, read from the artefact's own `META-INF/neoforge.mods.toml`
(`license = "MIT"`, author `Buuz135`); confirmed by `precheck-mod.py` (exit 0),
`dispatch-gate.py` (exit 0, first publication) and `licence-gate.py` (exit 0).
Publication needs the maintainer's approval (ARCHITECTURE §8). Upstream repo:
`Buuz135/SmithingTemplateViewer` (`source-map/recovered-b2.csv`, high confidence);
no clone was needed — the family inventory below is from the cached jar. Upstream
HTTP 404 during this wave, so no registry/PR API calls were made: the package is
**verified but held**.

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` (re-cut 2026-12-09, §11) + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`, R9: SDK
path dependency only, no `[workspace]`, no packed `Cargo.lock`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## 1. The artefact's family inventory (jar, not name)

`smithingtemplateviewer-1.0.4.jar`, **39,702 B**, SHA-256
`ab08b7e4cef635d095d244bae3dffa844b73748efa68450637120f332fc63f9f`, **29
entries**: 10 classes (`SmithingTemplateViewer`, `ClientModEvents`, `Config`,
`SmithingTrimWrapper`, JEI plugin/category/ClickHandler, EMI plugin/category/
recipe), `neoforge.mods.toml`, `MANIFEST.MF`, an access transformer, an empty
mixin config, three `lang/*.json` (201 B total) and one GUI sprite
(`textures/gui/buttons.png`, 13,885 B). **No** blocks, items, models, recipes,
loot tables or data files.

The classes decide the families: the JEI/EMI plugin gathers vanilla
`minecraft:smithing_trim` recipes (`JEIPlugin` looks up `smithing_trim`) into
`SmithingTrimWrapper`, and `JEISmithingViewerCategory` / `EMISmithingViewerRecipe`
draw the template, base, material and trimmed-armour preview under the label
`smithingviewer.category.name` = "Smithing Trim Viewer". The access transformer
exposes `SmithingTrimRecipe.template/base/addition` and
`SmithingTemplateItem.upgradeDescription` — confirmation that the data read is
the vanilla trim recipe's own fields.

## 2. Client oracle gate — PASS (before any code)

The brief requires a **parsed, fail-capable** screen/widget readback, with the
keybindbundles `ui` path as the precedent. Evidence:
`ports/_shared/evidence/smithingtemplateviewer/gate.log`.

- `ctl ui` is a stock pin command: "Every widget of the open screen: id, kind,
  label, bounds, value" (`horizon/docs/horizon-ctl-commands.md:86`).
- `mod_screen_open` / `mod_screen` / `mod_screen_close` and the `Widgets`
  handles are in the pinned SDK (`host/screens.rs`, `client/widgets.rs`).
- `ports/keybindbundles/notes.md` §2 proves the same path end-to-end on this pin.

Unlike `overlapless` (whose jar draws no pixel at all), this artefact's whole
product is a drawn viewer, so the widget labels differ with and without the
package — the readback **inverts**. Gate green; proceed.

## 3. TDD evidence

Red (`ports/_shared/evidence/smithingtemplateviewer/sdk-test-red.log`), before
the rules were implemented (stub methods returning defaults):

```
running 8 tests
test result: FAILED. 2 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out
failures:
    runtime::tests::detail_names_all_five_fields_of_the_selected_entry
    runtime::tests::empty_viewer_has_no_selection_and_reports_zero
    runtime::tests::new_sorts_entries_by_template_then_base_and_deduplicates
    runtime::tests::next_and_prev_wrap_in_both_directions
    runtime::tests::row_numbers_and_describes_an_entry
    runtime::tests::status_line_counts_and_indexes_the_selection
error: test failed, to rerun pass `--lib`
cargo_exit=101
```

Green (`sdk-test.log`): **`test result: ok. 10 passed; 0 failed`**,
`cargo_exit=0`. One assertion was corrected after the first green run: `row(1)`
is the *second* sorted entry (`ward`), not `sentry`; the test now checks both
rows. Clippy (`sdk-clippy.log`) `clippy_exit=0`, zero warnings.
`cargo fmt -- --check` (`sdk-fmt.log`) exit 0. Every cargo step ran through
`ports/tools/build-slot.sh`, forwarded to `AdLf-PC` — no `BUILD_LOCAL=1`, no bare
cargo build, no `--target-dir`.

## 4. Upstream differences / deviations (not defects)

1. **Host UI.** The jar registers categories into JEI/EMI; those mods do not
   exist in Horizon (the recipe viewer is built in and exposes no third-party
   category API). The same data is presented in a mod-owned screen opened by
   `/smithingtemplateviewer open`.
2. **Catalogue source — measured pin gap.** `Host::recipes_of_type` at this pin
   reads only the game's **custom** (mod-owned) recipe table
   (`native_hooks.rs:7324`, `self.recipes().custom.get(kind)`). A server-side
   `datapack_sync` request was implemented and proved to fire (`sync=1`), yet
   both the client and the integrated server reported **0** `smithing_trim`
   recipes while `minecraft:crafting` reported 1,266. The vanilla trim recipes
   exist as data files in the prepared 26.3 resources (18
   `data/minecraft/recipe/*_smithing_trim.json`), so the 18 `(template, pattern)`
   pairs are **carried in `runtime::VANILLA_TRIMS`**, with the recipe's two tags
   (`#minecraft:trimmable_armor`, `#minecraft:trim_materials`) as base/material
   and the base tag as result. They are unit-tested for count, sort and
   distinctness, and parsed in game. Mod-added trim recipes are not enumerated.
3. **Result id.** A `smithing_trim` result is the base armour with a trim
   component; its item id is the base's, so the result is the base tag.
4. **Buttons texture.** The jar's `buttons.png` is a rendered sprite with no
   parsed value; the mod-owned screen draws plain widget buttons and item icons.
   The 201 B of MIT locale files are carried verbatim.
5. **GUI size trap.** `--offscreen` gives a 427×240 GUI; a 440 px panel put three
   widgets off-screen and `ctl ui` silently omitted them. The panel is 380 px.

No upstream **defect** was found in the artefact: its classes and data are
internally consistent at this version.

## 5. Coverage table (parity rule)

| Family (jar evidence) | State | Assertion / reason |
|---|---|---|
| smithing trim catalogue (`JEIPlugin` `smithing_trim` lookup, `SmithingTrimWrapper`) | **tested** | in game: `/smithingtemplateviewer status` parses `recipes=18`; `ctl ui` status label carries the same count |
| template / base / material / pattern / result ids (`SmithingTrimRecipe` fields via AT) | **tested** | unit: `detail_names_all_five_fields_of_the_selected_entry`, `vanilla_entries_use_the_recipes_tag_slots`; in game: `ctl ui` detail label contains all five parsed ids |
| category title `smithingviewer.category.name` | **tested** | carried `en_us`/`ja_jp`/`tr_tr` byte counts (201 B); `ctl ui` title label "Smithing Trim Viewer" |
| selection cycle (JEI/EMI category focus + `ClickHandler`) | **tested** | unit: `next_and_prev_wrap_in_both_directions`; in game: `ctl click` on Next changes the parsed detail label from `bolt` to `coast` and `status selected=2/18` (differential) |
| armour trim preview (`GuiGraphics` + `buttons.png`) | **tested** (0.1.1 detail pane, 0.1.2 rows, 0.1.5 icons, 0.1.6 tag icons) | `ctl ui` detail label carries `preview=<base>-><result>` and `name=<Pattern>`; the rendered frame shows the panel, both arrows and the numbered rows; from 0.1.5 the selected entry's concrete item icons draw in a strip inside the panel, and from 0.1.6 tag slots draw their representative member (first sorted concrete member of the loaded ingredient — see §18); the `buttons.png` texture sprite itself is still not carried (plain widgets instead) — a documented deviation, not a gap |
| trim-pattern registry values for reference patterns (`RecipeTrimPattern::Reference`) | **tested** (0.1.7; was `blocked(trim-pattern-registry-value)`) | unit: `reference_pattern_resolves_its_registry_value`, `trim_pattern_resource_id_maps_a_reference_to_its_data_file`; in game: `ctl ui` detail at select 1 parses `name=Bolt decal=false` (coast/wild likewise; all 18 prepared `trim_pattern/*.json` measured `decal=false`), `SELFTEST=1` asserting `decal=unknown` ends EXIT:1; an unreadable pattern file keeps the unresolved reference (`decal=unknown`, unit-proved) |
| full 18-row list + row selector (`ClickHandler`/category list) | **tested** (0.1.2) | unit: `list_pane_numbers_every_one_of_the_eighteen_rows`, `select_moves_to_a_row_and_refuses_one_past_the_end`; in game: `/smithingtemplateviewer list` prints 18 numbered rows, `select 18` moves the parsed label to `name=Wild`, `selected=18/18`; `SELFTEST=1` asserts a 19th row and exits 1 |
| config (`Config`) | not ported | no mod-writable config surface at this pin; the viewer is stateless |
| EMI plugin/category/recipe | not ported | redundant with the JEI path — both describe the same category, and neither host exists in Horizon |

## 6. Verification (final, re-read from the artefacts)

- **Package**: `ports/smithingtemplateviewer/smithingtemplateviewer.hmod`,
  **13,868 B**, SHA-256 `41597b4079c3cc59be776a361ea2a30de750dfee98be68fd14e0e8cc0feef93c`,
  **10 entries** (`sdk-check.log`). No packed `Cargo.lock`, R9 tables only.
- **`check`**: `native-mod, format native-1/0a875da…/e59da909…, for 26.3`, `EXIT 0`.
- **Both `fits`**: pin `0a875da  made for`, `EXIT 0` (`sdk-fits.log`); other
  build `0b14f8a  fits`, `EXIT 0` (`sdk-fits-other.log`). A previous red
  (`PlayerRef::refresh` removed at the other build) was a local method name
  collision — renamed to `rewrite_widgets` and both builds went green.
- **In game** (launcher-built game, `Compiling smithingtemplateviewer (1 of 1)`,
  `--offscreen`, scratch home): `e2e-0.1.0.log` **PASS + EXIT:0**; unmodded
  control `e2e-control.log` no reply / no mod screen, **EXIT:1**;
  `e2e-selftest.log` impossible-label assertion, **EXIT:1**.
  `check-e2e-logs.py smithingtemplateviewer-e2e --strict` → `logs=3 ok=3
  missing-exit=0 bad-exit=0`.
- **Package gate**: `verify-sdk-package.py smithingtemplateviewer` → **1/1**.

## 7. Gaps

- `not ported`: the GUI sprite (no parsed oracle), the EMI duplicate category,
  the `Config` toggle (no mod config surface), and mod-added trim recipes
  (no vanilla recipe readback at this pin).

## 8. Next slice

**Family:** the trim-pattern/material detail pane — expand the selected row into
a full preview of the base → result armour with the pattern name, using the
`RecipeTrimPattern::Inline { description, decal }` data the pin exposes.

**Exact gap line:** §5 `armour trim preview … partial — the texture sprite is not
carried`.

**Why it fits the tier:** still `client-ui`/`client` — a mod-owned screen drawing
item icons and parsed text, no world state.

**In-game assertion (concrete):** with the 18-pattern catalogue loaded,
`ctl chat "/smithingtemplateviewer next"` must change the `ctl ui` detail label
from one containing `minecraft:bolt_armor_trim_smithing_template` to one
containing `minecraft:coast_armor_trim_smithing_template`, and `ctl messages`
must show `smithingtemplateviewer: recipes=18 selected=2/18 … pattern=minecraft:coast`;
a `SELFTEST=1` leg asserting the old label must end `EXIT:1`.

---

## 9. Slice 0.1.1 — trim-pattern/material detail pane (built, e2e blocked)

**Gate — GREEN (before any code).** Both required symbols are stamped at the
pin: `RecipeTrimPattern::Inline { asset_id, description: Tag, decal }` in
`ports/_shared/sdk/0a875da/crates/horizon-mod-vocab/src/item/recipe_rule.rs:106-121`
and `surface.json:157858`; the parsed client readback is `ctl ui` ("Every widget
of the open screen: id, kind, label, bounds, value",
`horizon/docs/horizon-ctl-commands.md:86`) and `ctl messages` (line 41), both
already proved end-to-end in §2. No `blocked(<symbol>)`.

**Data source.** The pinned 26.3 resources hold 18
`data/minecraft/trim_pattern/*.json` files with `asset_id`, `decal` and
`description` (`{"translate":"trim_pattern.minecraft.<id>"}`), resolved by
`assets/minecraft/lang/en_us.json` to names such as "Coast Armor Trim". These
are carried verbatim as `runtime::PATTERN_DETAILS`.

**TDD red** (`sdk-test-red-0.1.1.log`, before glue — stub `detail_pane` returned
the old label): `running 11 tests`, `test result: FAILED. 10 passed; 1 failed`,
the sole failure `runtime::tests::detail_pane_names_the_pattern_and_previews_base_to_result`
panicking with `the inline description names the pattern: template=minecraft:coast…`.
**Green** (`sdk-test.log`, regenerated after the final build): **`11 passed;
0 failed`**, `cargo_exit=0`; clippy `0 warning(s)` (`clippy_exit=0`), fmt exit 0.

**Glue.** `lib.rs::inline_view` builds the pin's `RecipeTrimPattern::Inline`
from the carried pattern, with `description` as a `Tag::compound` of the
translate key and `decal` read back from the handle; `detail_pane` renders
`template=… base=… material=… pattern=… result=… preview=<base>-><result>
name=<pattern name> decal=<bool>` into the mod-owned `ctl ui` widget label.
`status_line` (and therefore `ctl messages`) is unchanged: after
`/smithingtemplateviewer next` it reports `recipes=18 selected=2/18 …
pattern=minecraft:coast`.

**Package** `smithingtemplateviewer.hmod`, **16,028 B**, SHA-256
`89ef38fa17151b3d2f7bab4ec41595368d5f1d290bb6cfb734539728326cf211`, **10
entries**, version `0.1.1`, no packed `Cargo.lock`. `check` exit 0; **both
`fits` green with full shas**: `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` →
`0a875da  made for` (`sdk-fits.log`), `0b14f8acfd97fa2c750e42795249dcc981178ca4`
→ `0b14f8a  fits` (`sdk-fits-other.log`). An earlier attempt using
`Host::text_to_nbt` made the other build red (`text_to_nbt (removed)`);
building the description `Tag` directly from the carried JSON fixed it without
weakening the data. `verify-sdk-package.py` → **1/1**, including "package
matches the tree".

**In-game e2e — BLOCKED by a campaign-wide launcher/upstream failure, not by
this port.** `launcher-game.sh build` now fails before compiling with
`The mod tools for the Nov 20 update were refused: missing SDK assets:
runtime-x86_64-unknown-linux-gnu.tar.xz` (`e2e-0.1.1.log`, `EXIT:1`). The same
failure was measured independently by `keybindbundles`, `moreoverlays`,
`ironfurnaces` and `overloadedarmorbar` in the same window; the SDK release tag
answers HTTP 404 and the asset is absent from the local mirror and every cache.
Offline mode, `HORIZON_SDK_BASE` and restoring `surface.json` to the launcher
SDK cache were all tried and did not help. **No green 0.1.1 game leg exists.**
A fail-capable leg *was* obtained against the previous package:
`e2e-0.1.0-red-0.1.1.log` launches the 0.1.0 game, reads `ctl ui`, and fails
(`EXIT:1`) at `FAIL: the inline pattern name is missing from the detail pane` —
so the new assertion demonstrably inverts. `check-e2e-logs.py … --strict` →
`logs=5 ok=5 missing-exit=0 bad-exit=0` (it accepts the blocked/negative
`EXIT:1` legs); this is **not** a green gameplay result.

**Coverage update:** the `armour trim preview` row of §5 moves from `partial`
to `blocked(in-game-green: launcher-sdk-assets)` for its in-game half; the rule
and the inline handle are unit-proved and the package/gates are green.

**Resumed after the shared-cache repair (2026-11-25 11:34–11:43):** the repaired
`native/prebuilt/…/{runtime,api}` slices and their stamps were confirmed on
disk; the launcher lock was released correctly in the retry harness (the
earlier "native build … is running" repeats were my own diagnostic shell
holding the flock fd). With the lock free, ten blocking `build-slot.sh run
--step e2e` attempts still ended before compilation with the verbatim
`error: The mod tools for the Nov 20 update were refused: missing SDK assets:
runtime-x86_64-unknown-linux-gnu.tar.xz` (`e2e-0.1.1.log`, `EXIT:1`). Adding the
valid stamps next to the pinned SDK entry did not change the refusal. Other
ports (ironfurnaces, securitycraft, keybindbundles, industrialforegoing) hit the
same error in the same window. The 0.1.1 package remains built and gated;
`verify-sdk-package.py` re-checked 1/1 on the final bytes. Status stays
`blocked(in-game-green: launcher-sdk-assets)` until a green 0.1.1 game leg can
be recorded.

## 10. Next slice (0.1.2, after the environment is repaired)

**Family:** the chat-driven Navigation/Viewer controls and the full 18-row
detail list (`/smithingtemplateviewer list`, a numbered pane for every row).

**Exact gap line:** §9 "No green 0.1.1 game leg exists" — first re-run the
0.1.1 e2e once the launcher can build again; this slice is only dispatched
after that green leg is recorded.

**Why it fits the tier:** still `client-ui`/`client`, a mod-owned screen drawing
parsed text and item icons, no world state.

**In-game assertion:** `ctl chat "/smithingtemplateviewer list 18"` must put an
18th-row label containing `minecraft:wild_armor_trim_smithing_template` and
`name=Wild` in `ctl ui`, and `ctl messages` must report
`smithingtemplateviewer: recipes=18 selected=18/18 … pattern=minecraft:wild`;
a `SELFTEST=1` leg asserting row 19 must end `EXIT:1`.

## 11. Slice — full 18-row list pane + row selector (2026-12-09, SDK 11cd443)

**Re-cut first.** `repin-port.sh smithingtemplateviewer --bump patch --apply` moved the manifest from
`0a875da…` to `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, version `0.1.1` → `0.1.2`, and re-staged
`.horizon/sdk/` from `ports/_shared/sdk/11cd443/`. **Manifest diff:** exactly two lines — `version` and
`[native] horizon`; the hand-wrapped `description` is byte-identical, and `mixins`/`game`/`api` did not move.
Tree note: this port ships no `Cargo.lock`, so its ladder is `cargo test --offline` (not `--locked`, which
refuses to create a missing lock file); that is what every log here ran.

**Family and the gap line.** The previous `## Next slice` (0.1.2) named the chat-driven full list and the
row selector. Gap line, one sentence: **§10 "In-game assertion: `ctl chat \"/smithingtemplateviewer list 18\"`
must put an 18th-row label containing `minecraft:wild_armor_trim_smithing_template` and `name=Wild` in
`ctl ui`" — the viewer had `row(i)` but no way to print or jump to the rows, so the catalogue could only be
walked one step at a time.** This slice closes that gap and, because the pin's launcher now builds again,
also discharges the 0.1.1 `blocked(in-game-green: launcher-sdk-assets)`.

**TDD.**
- Red `sdk-test-red-0.1.2.log`: `test result: FAILED. 11 passed; 2 failed` — the two new tests only
  (`list_pane_numbers_every_one_of_the_eighteen_rows`, `select_moves_to_a_row_and_refuses_one_past_the_end`),
  both panicking `not implemented`.
- Green: `test result: ok. 13 passed; 0 failed`, `cargo_exit=0`; clippy `--all-targets -D warnings` exit 0,
  zero warnings; `cargo fmt -- --check` exit 0. Every cargo step ran through `build-slot.sh` and was
  forwarded to the remote box — no `BUILD_LOCAL=1`, no bare cargo, no `--target-dir`.

**Glue.** `runtime::Viewer::list_pane` joins every `row(i)` into one line; `Viewer::select(index)` bounds-checks
and refuses out-of-range rows without moving the selection. `lib.rs` gained the `list` and `select <n>`
command actions (both rewrite the same parsed widget labels the screen draws) and the help text names them.

**Gates (both name the pin).** `check`: `smithingtemplateviewer 0.1.2 (native-mod, format
native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`,
exit 0. `fits --build 11cd443`: `11cd443  made for`, exit 0.

**Package.** `smithingtemplateviewer.hmod`, **19,121 B**, SHA-256
`273ea20cbdc5d8bde6cc1cceed0985c03a75cf5970350d7db97a1125707519fe`, 11 entries, version `0.1.2`.

**In game** (launcher-built game, `--offscreen`, scratch home, `Compiling smithingtemplateviewer (1 of 1)`):
- default leg **PASS + EXIT:0** — `recipes=18`, `ctl ui` detail `…name=Bolt decal=false`, `/next` moves it to
  `coast` with `notice=next`, Previous restores it, `/list` prints 18 numbered rows (`1/18 …bolt` …
  `18/18 …wild`), `/select 18` parses `selected=18/18 … pattern=minecraft:wild` and the detail label reads
  `name=Wild`, Escape closes the screen;
- counterfactual `SELFTEST=1` **FAIL + EXIT:1** at `FAIL: SELFTEST: the inverted assertion is alive; the old
  label is gone` — the bolt label really is gone after `next`, so the assertion can fail;
- `e2e-0.1.2-viewer.png` opened with the `read` tool: the panel renders the **Smithing Trim Viewer** title
  bar, `< Previous` / `Next >`, a detail strip ending `…name=Wild decal=false`, the status line
  `smithingtemplateviewer: recipes=18 selected=18/18`, and rows `1/18 bolt`, `2/18 coast`, `3/18 dune`,
  `4/18 eye`, `5/18 flow`. It agrees with the parsed `ctl ui` widget set.

**Visual defect found and NOT fixed (next slice's job).** In that same frame the row text and the two wide
label buttons overflow the 380 px panel and bleed past its right edge onto the world. The parsed readback is
unaffected (`ctl ui` carries the full label), so this is a *layout* bug, not a data bug: labels are longer
than the panel is wide and are not clipped or scrolled. Recorded honestly rather than papered over; the
§5 preview row keeps its "texture sprite not carried" deviation. **Closed in 0.1.4 (§14):** wrapped/clipped
drawing inside a scissored, opaque panel; the parsed band assertion on the 0.1.4 frame reads
`RIGHT_TEXT=0 LEFT_TEXT=0` where the same definition counted 54/204 on the 0.1.3 frame.

**Verification lines.** `check-e2e-logs.py smithingtemplateviewer --strict` → `logs=6 ok=6 missing-exit=0
bad-exit=0`; `check-skills.py --notes ports/smithingtemplateviewer --strict` → `SKILLS GATE: PASS`.
Evidence: `ports/_shared/evidence/smithingtemplateviewer/repin-11cd443/` (`REPORT.md`, both e2e legs, the
screenshot, the four gate logs and the red test log).

## 12. Slice 0.1.3 — reviewer fix: runtime vanilla data + VALIDATION.md (2026-12-11, pin `11cd443`)

**Reviewer items (PR #1916, NikitaMGrimm, verbatim basis).** *"It's **blocked on Mojang
data (item 4)**. `src/runtime.rs:24` hardcodes the 18 vanilla smithing-trim recipes, and
`src/runtime.rs:132` hardcodes the vanilla trim-pattern table. MOD-POLICY counts copied
game-data tables as Mojang data. **Fix:** 1. Read the recipes and trim patterns from the
player's loaded game data at runtime, using the recipe and registry access in the mod
API, instead of embedding them. 2. Add the `VALIDATION.md` or build output that
`RECEIPT.md:16` points to (item 7), as on #1915."*

**Gate (measured at the pin, before any code; `reviewerfix-gate.log`).** The §4 claim
("`recipes_of_type` exposes only custom recipe types") is stale at `11cd443`:
`Host::recipes_of_type` (`crates/horizon-mod-vocab/src/host/recipes.rs:29`, doc `:9-16`)
answers vanilla types from the live table, and both smithing serializers report kind
`minecraft:smithing` (pin `crates/horizon-client/src/crafting/mod_kinds.rs:40-41`), typed
as `RecipeRule::SmithingTrim { template, base, addition, pattern }`
(`recipe_rule.rs:155-164`, SDK) with `RecipeTrimPattern::Reference(String)` /
`Inline { asset_id, description, decal }` (`recipe_rule.rs:110-122`). The game parses a
string `pattern` to `Reference` and an object pattern to `Inline` (pin
`crates/horizon-client/src/stations.rs:719-732`) — vanilla's 18 recipes use the string
form. **No mod-facing read resolves a `Reference` to its registry value:**
`registry_entry`/`registry_entries` carry only the registry and entry identifiers
(`host/keys.rs:33,38`; `content/registry_entry.rs:8-13`), and `LevelRef::datapack_read`
covers only registries a mod declared, with vanilla registries refused
(`parts/datapack_registries.rs:51-56`; `host/levels.rs:126-133`). So: recipes and pattern
ids are runtime-present; the trim-pattern registry *value* (description/decal of a
`Reference`) is `blocked(trim-pattern-registry-value)`.

**Per-item verdicts.**
1. *Recipes (item 4, first half) — **fixed**.* `VANILLA_TRIMS` and `vanilla_entries()`
   are deleted. `load(host)` reads `recipes_of_type("minecraft:smithing")`, keeps the
   `SmithingTrim` rules, and labels the slots from the loaded recipe files
   (`Recipe.json`, falling back to the parsed ingredient's display order), so tag slots
   stay tags (`#minecraft:trimmable_armor`) exactly as the pack wrote them. Mod-added
   trim recipes now appear too.
2. *Trim patterns (item 4, second half) — **fixed for ids and inline values;
   `blocked(trim-pattern-registry-value)` for reference values**.* `PATTERN_DETAILS` is
   deleted. An `Inline` pattern's asset id, description and decal come from the loaded
   recipe. A `Reference` pattern contributes its id from the recipe; the pure runtime
   derives the display name from the id's path tail (the tail vanilla's
   `trim_pattern.minecraft.<path>` keys carry — pin `stations.rs:1840`) and reports
   `decal=unknown` rather than inventing a flag. No 18-row table remains anywhere in
   `src/`.
3. *VALIDATION.md (item 7) — **fixed**.* Added at the port root in the #1915 shape
   (ladder table with exact commands/results). It is not packed in the `.hmod`
   (10 entries); the publisher carries it: `var/autopilot/publish.py` copies `FILES`
   (which lists `VALIDATION.md` at `:19-21`) into the author repo and its generated
   `RECEIPT.md` points at it (`:145-154`).

**TDD.** Red (`reviewerfix-test-red.log`): `FAILED. 13 passed; 3 failed`, exit 101 — the
three new loaded-record tests (new pattern id flows through, slot labels verbatim,
detail pane names/decal honesty) against stub rules. Green: **13 passed, 0 failed**;
clippy `-D warnings` exit 0; `cargo fmt --check` exit 0. Every cargo step ran through
`build-slot.sh` forwarded to the remote runner — `BUILD_LOCAL` unset for all steps, no
scoped local step was needed. Test fixtures use two hand-made loaded records (coast
reference, example wave inline) — test data, not shipped tables.

**Package 0.1.3.** `smithingtemplateviewer.hmod`, **18,532 B**, SHA-256
`0cc6b466e46eb73a4a71b53010052f19084ebd7add2bc360e346bea489c8984c`, 10 entries, version
`0.1.3`. Built twice with `rm -f Cargo.lock && cargo horizon-mod build` — `cmp`-identical,
**no packed `Cargo.lock`** (0.1.2 packed one; the lock is deleted before each build and
the port tree carries none). `check`: `0.1.3 (native-mod, format
native-1/11cd443…/e59da909…, for 26.3)`, exit 0. `fits --build 11cd443…`: `11cd443  made
for`, exit 0. `verify-sdk-package.py` → **1/1** (including "no packed Cargo.lock").

**In game** (launcher-built game, `Compiling smithingtemplateviewer (1 of 1)`,
`--offscreen`, scratch home):
- default leg **PASS + EXIT:0** — `open` reports `recipes=18` from the loaded table;
  `ctl ui` detail `…name=Bolt decal=unknown`; `next` → `selected=2/18 …
  pattern=minecraft:coast`; Previous restores bolt; `list` numbers 18 rows;
  `select 18` → `selected=18/18 … pattern=minecraft:wild`, detail `name=Wild
  decal=unknown`; Escape closes;
- counterfactual `SELFTEST=1` **FAIL + EXIT:1** at `FAIL: SELFTEST: the inverted
  assertion is alive; the old label is gone`;
- `e2e-0.1.3-viewer.png` opened with `read`: title bar, `< Previous` / `Next >`, detail
  strip ending `name=Wild decal=unknown`, status `recipes=18 selected=18/18`, rows
  `1/18 bolt` … `5/18 flow` — agreeing with the parsed `ctl ui` set. **The §11
  text-overflow defect is still present** (label text bleeds past the panel's right
  edge); recorded, not claimed fixed — it is the next slice below.

**Gates.** `check-e2e-logs.py smithingtemplateviewer --strict` → `logs=8 ok=8
missing-exit=0 bad-exit=0`; `check-slice.py smithingtemplateviewer --strict` → exit 0
(see the slice report). Evidence: `ports/_shared/evidence/smithingtemplateviewer/
reviewerfix-*` plus `e2e-0.1.3.log` / `e2e-selftest-0.1.3.log` and the screenshot under
`smithingtemplateviewer-e2e/`.

Changelog 0.1.3: read the smithing-trim catalogue and trim patterns from the loaded
game data (`recipes_of_type("minecraft:smithing")`); delete the embedded
`VANILLA_TRIMS`/`PATTERN_DETAILS` tables; registry-reference patterns report
`decal=unknown` (no registry-value read at this pin); add `VALIDATION.md`; no packed
`Cargo.lock`.

## 14. Slice 0.1.4 — panel layout: wrap/clip + scroll offset (2026-12-11, pin `11cd443`)

**Measured first** (`layout-measure.log` in evidence, from the 0.1.3 frame and the code): GUI
427×240, screenshot 1280×720 (scale 3). The panel claim checks out — 380 px wide centred at
GUI x=23..403 (PNG 69..1208) — but the 0.1.3 panel was 236 px tall from y=28, so its bottom (264)
and the item icons below the rows were off-screen. White-text row groups right of the panel sit
exactly at the six `draw.text` row lines (GUI y 148/170/192/214/236): the rows bleed right. The
left-edge fragments are wrapped chat-HUD lines (status/`list` output) showing bright left of the
panel and faint through its alpha-`F0` fill — HUD text, not panel drawing; the pin scissored the
wide buttons' labels to their rects already (`scrolling_text_around_at`'s `clip_since`). Pin
primitives measured: `DrawContext::text_width` and `push_clip`/`pop_clip` scissor
(`host/draw.rs:107,205,211` at the pin).

**Rules stated before coding (pure `runtime`, TDD red first — 5 new tests failed against stubs,
13 passed, exit 101, `layout-test-red.log`).**
- *Wrap:* detail/status labels word-wrap by measured width to the 360 px inner width (380 − 2×10);
  a token wider than that hard-breaks at measured prefixes.
- *Clip:* rows are single lines clipped to the longest prefix fitting 360 px; and the whole frame
  is scissored — `push_clip(frame)` after the panel fill, `pop_clip()` at the end — so nothing
  drawn in the hook call lands outside the frame. The panel fill is now opaque (`FF121418`).
- *Scroll:* `scroll_offset(selected, total, visible) = min(selected − (visible−1), total − visible)`
  (0 when everything fits), so the selected row is always in the window and both ends clamp.

**Glue.** `screen_render_post` lays out a 380×(h−16) panel at y=8: title strip, the two arrow
buttons, the wrapped detail paragraph (5 lines for row 18), the wrapped status paragraph (4),
then the scrolled row window — 2 rows fit at 240 GUI px, so `select 18` shows rows 17/18 with 18
green. Item icons draw only when leftover space allows (never at 240 px, as in 0.1.3 where they
were off-screen). One measured pin fact shaped the code: `ctl ui` lists only widgets the last
frame *drew* (`ui_nodes` reads last-frame narratable registrations), so title/detail/status are
painted through `draw.widget_button` like the arrows, and the detail/status sprites are then
painted over with the panel fill and replaced by the wrapped lines — the widgets keep their full
labels and paragraph-sized rects for `ctl ui`, and no scrolling label is ever visible. No probe
or debug drawing is in the shipped source (temporary PNG crops used for measurement stayed in
`/tmp`; the band parser lives in `tools/e2e.sh`, the harness, not the package).

**TDD/gates.** Green: **18 passed** (was 13), clippy `-D warnings` exit 0, `cargo fmt --check`
exit 0 — all cargo through `build-slot.sh`, forwarded, `BUILD_LOCAL` unset, no scoped local step.
Package `smithingtemplateviewer.hmod` **0.1.4, 22,474 B**, SHA-256
`49f7957f9652e0a8fdedbd1e6ed11ac019860ada4c2f21d81a8d8ba12f2fc99c`, 10 entries, built twice
`cmp`-identical with `rm -f Cargo.lock` first (no packed lock); `check` and `fits --build
11cd443…` exit 0; `verify-sdk-package.py` 1/1.

**In game** (launcher-built, `Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`):
default leg **PASS + EXIT:0** — `recipes=18` from the loaded catalogue, detail
`…name=Wild decal=unknown` in `ctl ui` (full label), next/Previous, `list`, `select 18`, Escape.
Band assertion (edges asserted: **both**): 2 px bands at GUI x=[403,405) and [21,23), over
GUI y=[33,232), counting text-coloured pixels (near-white/muted min≥165 spread≤32, or active
green) in the stdlib-decoded PNG — **`RIGHT_TEXT=0 LEFT_TEXT=0`**; the same definition on the
0.1.3 frame counted 54 right / 204 left. The left band needs the chat HUD gone, not panel fixes:
F1 did not hide chat with the mod screen open (measured), so the harness waits 240 ticks for the
vanilla chat fade before the screenshot. `SELFTEST=1` asserts the right band *is* occupied and
ends **FAIL + EXIT:1**. The screenshot opened with `read` agrees with the parse: opaque panel,
title strip, arrows, 5-line detail ending `name=Wild decal=unknown`, 4-line status, rows 17/18
and green 18/18 clipped inside the panel; the tutorial overlay at the top-right is HUD drawn over
the panel corner (above the asserted y-range), not panel bleed. Gates:
`check-e2e-logs.py smithingtemplateviewer --strict` → `logs=10 ok=10`, exit 0;
`check-slice.py smithingtemplateviewer --strict` → exit 0 (slice report).

Changelog 0.1.4: panel layout — wrap detail/status labels to the 360 px inner width, clip rows
to measured prefixes, scroll the row window to keep the selection visible, scissor the whole
frame, opaque panel; catalogue behaviour unchanged (`recipes=18`, `decal=unknown`).

## 15. Next slice

**Family:** the item-preview icons — draw the selected entry's template/base/material/result
icons inside the frame at the 240 px GUI height (a compact strip, 16 px icons), where today they
are skipped for lack of leftover space and were off-screen in 0.1.3.

**Exact gap line:** §14 "Item icons draw only when leftover space allows (never at 240 px, as in
0.1.3 where they were off-screen)."

**Why it fits the tier:** still `client-ui`/`client` — pure `ScreenRenderPost` drawing inside the
existing scissored panel; no new API surface, no catalogue change.

**In-game assertion (concrete):** with `select 1` (bolt), the parsed screenshot shows the bolt
template icon's pixels in a strip inside the panel (counted in the icon band, >0) while both
outside-panel bands stay 0 and `ctl ui` is unchanged; a `SELFTEST=1` leg asserting the icon band
is empty must end `EXIT:1`.

---

## 16. Slice 0.1.5 — item-preview icons in frame (2026-12-11, pin `11cd443`)

**Gate — PASS (measured before any code; `icons-gate-measure.log`).** The pin's draw surface
carries arbitrary item icons into a `DrawContext` clip: `DrawContext::item(item: ItemKey,
at: [f32; 2], size: f32) -> bool` — "Item `item`'s icon … `size` GUI pixels square (16 in a
slot); false for an unknown item" (`ports/_shared/sdk/11cd443/crates/horizon-mod-vocab/src/host/draw.rs:74-76`),
the modelled variant `item_model` (`draw.rs:45`), and the id resolution `Host::item_key`
(`host/items.rs:19-22`). The scissor discipline is the existing `push_clip`/`pop_clip`
(`draw.rs:205,211`). No `blocked(<symbol>)`.

**Measure (240 GUI px, from the 0.1.4 code + log).** Frame y=8..232, inner-area bottom 222;
at select 1 bolt the detail paragraph is 5 lines and the status 4 (0.1.4 RAW `ctl ui` bounds
`[33,70,360,60]` / `[33,134,360,48]`), so rows started at GUI y=188. The 0.1.4 icon attempt drew
24 px icons at y=218 ending 242 — past the panel bottom — and was skipped. Free row area was
34 px: too small for that placement, sufficient for a bottom-anchored 16 px strip once the
paragraphs compact.

**Rule stated before coding (pure `runtime`, TDD red first — 3 new tests failed against stubs,
18 passed, exit 101, `icons-test-red.log`).**
- *Strip:* `icon_layout(inner_x, rows_y, area_bottom, row_height, max_rows, has_entry)` anchors
  a 16 px strip at `area_bottom − 16`, cells at a 20 px pitch (`icon_cell`), template/base/
  material/result in order; rows fit above it (4 px gap kept), so the strip rect is fixed
  regardless of how many lines the paragraphs wrapped to. No entry, or no room above the rows,
  means no strip and rows reclaim the area.
- *Compact paragraphs:* `LINE_HEIGHT` 12 → 10 px in the glue (vanilla font lines are 9), which
  at 240 px puts rows at y=170 and still leaves two visible rows above the strip (y=206..222) —
  the row window behaviour of 0.1.4 is preserved (`select 18` still shows 17/18 + green 18/18).

**Glue.** `screen_render_post` asks `runtime::icon_layout` for the strip and the visible-row
count, draws rows as before inside the frame clip, then draws each resolvable id with
`draw.item(key, cell, ICON_SIZE)` (16). Vanilla loaded entries label base/material/result as
tags (`#minecraft:trimmable_armor`, `#minecraft:trim_materials`), which do not parse as item
identifiers, so only the template cell draws for them; concrete base/material ids (mod-added
recipes) draw in their cells. No probe/debug drawing ships (grep of `src/` clean; the strip
parser lives in `tools/e2e.sh`, the harness).

**TDD/gates.** Green: **21 passed** (was 18), clippy `-D warnings` exit 0 (one collapsible-if
found and fixed), `cargo fmt --check` exit 0 — all cargo through `build-slot.sh`, forwarded,
`BUILD_LOCAL` unset, no scoped local step. Package `smithingtemplateviewer.hmod` **0.1.5,
24,516 B**, SHA-256 `55f775e7cf3440c14bc7545dcf057cebab14c49f90f90879eaa67acd815b1fbe`, 10
entries, built twice `cmp`-identical with `rm -f Cargo.lock` first (no packed lock); `check`
and `fits --build 11cd443…` exit 0; `verify-sdk-package.py` 1/1.

**In game** (launcher-built, `Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`):
default leg **PASS + EXIT:0** — `recipes=18`, detail `…name=Bolt decal=unknown`, next/Previous,
`list`, `select 18`, Escape; `ctl ui` labels unchanged (detail rect now `[33,70,360,50]`, status
`[33,124,360,40]` at the compact pitch). Strip derivation (stated in the harness before play):
template cell GUI `[33,206,16,16]` → PNG (1280×720, scale 3) x[99,147) y[618,666); a strip pixel
is any decoded pixel ≠ the panel fill `(18,20,24)` — **`STRIP_TEMPLATE=1476
STRIP_OTHER_CELLS=0`** on the select-1 frame. Bands on the select-18 frame: **`RIGHT_TEXT=0
LEFT_TEXT=0`**. `SELFTEST=1` asserts the bolt strip is empty and ends **FAIL + EXIT:1**
(`FAIL: SELFTEST: the bolt icon strip is occupied…`). Both screenshots opened with `read` agree
with the parse: at select 1 the bolt template icon (copper plate, blue bolt) sits inside the
panel's bottom-left with green `1/18` and `2/18` rows above it; at select 18 the wild template
icon shows with rows 17/18 and green 18/18; paragraph text is compact but not overlapping.
Gates: `check-e2e-logs.py smithingtemplateviewer --strict` → `logs=12 ok=12`, exit 0;
`check-slice.py smithingtemplateviewer --strict` → exit 0 (slice report).

Changelog 0.1.5: draw the selected entry's item icons in a bottom-anchored strip inside the
panel at 240 GUI px (16 px cells, template/base/material/result; tag slots stay empty), compact
paragraph pitch so two rows still fit, catalogue behaviour unchanged (`recipes=18`,
`decal=unknown`).

## 17. Next slice

**Family:** representative icons for the tag slots — resolve the loaded recipe's base/material
(`#minecraft:trimmable_armor`, `#minecraft:trim_materials`) ingredients to a representative
concrete member each and draw those in strip cells 1–3, so the strip previews all four slots
instead of only the template.

**Exact gap line:** §16 "only the template cell draws for them; concrete base/material ids …
draw in their cells" — vanilla entries' cells 1–3 are empty by measurement
(`STRIP_OTHER_CELLS=0`).

**Why it fits the tier:** still `client-ui`/`client` — same `DrawContext::item` surface and
strip; the load step already keeps each `Ingredient` (`order`/`items`) beside its label, so the
representative is read from loaded data, not invented. The representative choice must be stated
as a deviation (a tag has no single icon).

**In-game assertion (concrete):** at `select 1` (bolt) the parsed select-1 screenshot shows
non-panel pixels in strip cells 1–3 as well as cell 0 (`STRIP_OTHER_CELLS>0`, stated threshold
per cell) while both outside bands stay 0 and `ctl ui` labels are unchanged; a `SELFTEST=1` leg
asserting cells 1–3 empty must end `EXIT:1`. Carried sub-gap unchanged:
`blocked(trim-pattern-registry-value)` (`decal=unknown`).

## 18. Slice 0.1.6 — representative icons for tag slots (2026-12-11, pin `11cd443`)

**Gate — PASS (measured before any code; `tagicons-gate-measure.log`).** The loaded recipe's
`Ingredient` carries the expanded membership as strings: SDK vocab `Ingredient.items`/`order` —
"a set of accepted items (expanded from an item, list or tag)" with `items: HashSet<String>` the
full candidate set and `order` the display order
(`ports/_shared/sdk/11cd443/crates/horizon-mod-vocab/src/item/crafting.rs:32-54`) — and the pin
parser expands a `#tag` ingredient at recipe load via `item_tag_order`
(`ports/_shared/pins/horizon-11cd443/crates/horizon-client/src/crafting/ingredient.rs:252-282`).
The merged-tag service corroborates (`Tags::items` in vanilla order, `world/tags.rs:53-61`, via
`host.tags()`, `host/tags.rs:7-11`) but was not needed: membership arrives with the recipe the
viewer already loads. No `blocked(<symbol>)`.

**Representative-choice rule (stated before coding/playing).** First sorted member: the
lexicographically smallest concrete (non-`#`) member id of the fully expanded tag; a concrete
slot represents itself; an empty/unknown tag leaves the cell empty. From the loaded 26.3 tag
data (`data/minecraft/tags/item/`, `trimmable_armor` expanding its nested foot/leg/chest/head
tags): `#minecraft:trimmable_armor` (29 members) → `minecraft:chainmail_boots` (vanilla-order
first would be `leather_boots`); `#minecraft:trim_materials` (11 members) →
`minecraft:amethyst_shard`; result is the base tag → `minecraft:chainmail_boots`. This is a
deviation to state plainly: a tag has no single icon, so the strip shows one named member per
tag slot, chosen deterministically, while `ctl ui` labels keep printing the tag itself.

**TDD red first (pure `runtime`; 3 new tests failed against stubs, 21 passed, exit 101,
`tagicons-test-red.log`).** `representative_picks_the_first_sorted_member_of_a_tag_slot`,
`representative_keeps_concrete_slots_and_leaves_unknown_tags_empty`,
`icon_ids_map_all_four_cells_and_follow_the_selection`. Green: **24 passed** (was 21), exit 0;
clippy `-D warnings` exit 0; `cargo fmt --check` exit 0 (after re-wrapping two calls) — all
cargo through `build-slot.sh`, forwarded, `BUILD_LOCAL` unset, no scoped local step.

**Glue.** `load()` injects each base/addition ingredient's `items ∪ order` member ids into
`LoadedTrim::with_slot_members`; `Viewer` resolves each row's four cell ids once at load via
`runtime::icon_ids` (`representative_id` per slot, result sharing the base membership);
`screen_render_post` draws `selected_icon_ids()` inside the existing frame clip with the same
`draw.item` surface as 0.1.5. Template cell logic is unchanged (a concrete slot represents
itself). No probe/debug drawing ships (grep of `src/` clean; the per-cell parser lives in
`tools/e2e.sh`).

**Package `smithingtemplateviewer.hmod` 0.1.6, 26,307 B**, SHA-256
`f8bd3633cacdc0d71a9dee133976b0c5a995e7ef0cad4026289d580208d99830`, 10 entries, built twice
`cmp`-identical with `rm -f Cargo.lock` first (no packed lock); `check` and `fits --build
11cd443…` exit 0; `verify-sdk-package.py` 1/1.

**In game** (launcher-built, `Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`):
default leg **PASS + EXIT:0** (`e2e-0.1.6.log`) — `recipes=18`, detail `…name=Bolt
decal=unknown` in `ctl ui` (labels unchanged from 0.1.5), next/Previous, `list`, `select 18`,
Escape. Strip on the select-1 frame, per cell (panel fill `(18,20,24)`, cells at GUI
[33,206,16,16] stepping 20 px): **`CELL0=1476 CELL1=792 CELL2=801 CELL3=792
STRIP_OTHER_CELLS=2385`** — CELL0 is byte-count-identical to 0.1.5's `STRIP_TEMPLATE=1476`
(template unchanged), CELL1=CELL3 are the same boots icon, CELL2 the shard. Bands on the
select-18 frame: **`RIGHT_TEXT=0 LEFT_TEXT=0`**. Counterfactual `SELFTEST=1`
(`e2e-selftest-0.1.6.log`) asserts cells 1–3 empty and ends **FAIL + EXIT:1** at
`FAIL: SELFTEST: strip cells 1-3 are occupied…`. Both screenshots opened with `read` agree
with the parse: at select 1 the strip shows the bolt template icon, a chainmail-boots pair, a
purple amethyst shard and the boots pair again; at select 18 the wild template icon with the
same three representatives. Gates: `check-e2e-logs.py smithingtemplateviewer --strict` →
`logs=14 ok=14`, exit 0; `check-slice.py smithingtemplateviewer --strict` → exit 0.

Changelog 0.1.6: draw a representative icon in each tag strip cell (first sorted concrete
member of the loaded ingredient: trimmable_armor → chainmail_boots, trim_materials →
amethyst_shard, result → chainmail_boots); template cell and `ctl ui` labels unchanged;
catalogue behaviour unchanged (`recipes=18`, `decal=unknown`).

## 19. Next slice

**Family:** re-verify the carried sub-gap `blocked(trim-pattern-registry-value)` — gate first
on any mod-facing read that resolves a `RecipeTrimPattern::Reference` to its registry value
(description/decal) at this pin, replacing the `decal=unknown` fallback if one exists.

**Exact gap line:** §18/changelog "catalogue behaviour unchanged (`recipes=18`,
`decal=unknown`)" and §13's measured verdict that no read resolves a `Reference` pattern's
registry value (`registry_entry` carries identifiers only; `datapack_read` refuses vanilla
registries).

**Why it fits the tier:** still `client-ui`/`client` — if a value read exists it feeds the same
pure `detail_pane_loaded` rule and the same parsed `ctl ui` label; if it does not, the slice is
an evidence-only re-verification that keeps the 0.1.6 legs green with no package change (per
the blocked-slice re-check rule).

**In-game assertion (concrete):** at `select 1` (bolt) the `ctl ui` detail label must parse
`decal=<bool>` with the bolt pattern's actual 26.3 `trim_pattern/bolt.json` value instead of
`decal=unknown`, the strip bands stay 0 and `ctl ui` labels otherwise unchanged; a
`SELFTEST=1` leg asserting `decal=unknown` must end `EXIT:1`. If the gate finds no surface,
report `blocked(<symbol>)` with the citations and ship no version.

## 20. Slice 0.1.7 — trim-pattern registry values resolved via `resource()` (2026-12-11, pin `11cd443`)

**Gate — PASS (measured before any code; `trimregistry-gate.log`). A surface exists**, so
`blocked(trim-pattern-registry-value)` (§13) closes. Per-candidate verdicts:

1. *Pattern type* — `Reference(String)` carries no value; only `Inline` has
   `asset_id`/`description`/`decal` (`sdk …/item/recipe_rule.rs:106-122`; surface
   `:173670-173725`). No read here.
2. *Recipe-load conversion* — no enrichment: pin `api_values.rs:550-567` maps
   Reference→Reference; pin parse `stations.rs:719-732` keeps string patterns named.
   The game resolves named holders internally (`stations.rs:1069`); mods never see it.
3. *`registry_entry`/`registry_entries`* — identifiers only (`host/keys.rs:29-38`;
   `content/registry_entry.rs:8-13`: `registry` + `id`). The 0.1.3 route still binds.
4. *Datapack-registry reads* — mod-declared only (`host/levels.rs:125-157`);
   declaration refused for vanilla/other namespaces and client-only packages
   (`parts/datapack_registries.rs:38-56`). The 0.1.3 route still binds.
5. *Tags-analogous services* — none for patterns: `Tags` is block/item/fluid
   membership (`world/tags.rs:24-107`); pin-internal
   `DisplayResources::trim_pattern -> bool` (`recipe_book/mod_index.rs:21`) is not
   in the mod_api surface and answers existence only.
6. *Pin-internal `TrimRegistry`* (`horizon-client-render/src/trims.rs:166-202`) —
   stores only the `asset_id` string per pattern, no decal/description; internal
   crate, zero SDK surface hits. Not callable by mods.
7. **`Host::resource(PackType::ServerData, id)` — PRESENT.** `host/resources.rs:8-20`:
   the winning bytes of server data, `PublishedResources` access (same level as
   `recipes_of_type`), "`minecraft:vanilla` kept unless disabled"; surface
   `trait:prelude::ResourcesHost` (`surface.json:80741-80744`), Host bounds include
   it (`:71249`), `ClientHost` bounds `Host` (`:59212`). Pin impl
   `native_resources.rs:13-37` reads `data/<namespace>/<path>` from the game's own
   data source first (its test at `:89-97` reads a vanilla file the same way). The
   prepared `data/minecraft/trim_pattern/bolt.json` carries `decal:false` — so
   `resource(ServerData, "minecraft:trim_pattern/bolt.json")` resolves a reference.

**Resolution rule (stated before coding/playing).** At load, a `Reference(id)` is
resolved through that read: `trim_pattern_resource_id` maps the id to
`<namespace>:trim_pattern/<path>.json`; the file's `decal` (required) and
`description` attach via `LoadedPattern::with_registry_value`. Any
missing/unreadable/unparseable/decal-less file keeps the bare reference
(`decal=unknown`) — never an invented flag. Inline patterns are unchanged. All 18
prepared vanilla pattern files measure `decal=false`.

**TDD red first (pure `runtime`; 2 new tests failed against stubs, 24 passed,
exit 101, `trimregistry-test-red.log`).** `reference_pattern_resolves_its_registry_value`
(bolt decal=false in the pane, inline wave unchanged),
`trim_pattern_resource_id_maps_a_reference_to_its_data_file`. Green: **26 passed**
(was 24); clippy `-D warnings` exit 0; `cargo fmt --check` exit 0 after re-wraps —
all through `build-slot.sh`, forwarded, `BUILD_LOCAL` unset, no scoped local step.

**Glue.** `lib.rs::resolved_reference(host, id)` performs the `resource()` read and
JSON extraction; `loaded_pattern(pattern, host)` resolves references and passes
inline patterns through untouched. The manifest description now says the pane reads
loaded pattern data (inline and registry-resolved). No probe/debug drawing ships
(the decal assertions live in `tools/e2e.sh`).

**Package `smithingtemplateviewer.hmod` 0.1.7, 27,534 B**, SHA-256
`c7acf28f0452dbc5d677083b9b6ae26cb5a5c380b8b59e85600115a4f9733bc4`, 10 entries, built
twice `cmp`-identical with `rm -f Cargo.lock` first (no packed lock); `check` and
`fits --build 11cd443…` exit 0; `verify-sdk-package.py` 1/1.

**In game** (launcher-built, `Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`):
default leg **PASS + EXIT:0** (`e2e-0.1.7.log`) — `recipes=18`; select-1 detail
`…name=Bolt decal=false` in `ctl ui` (not `unknown`), next → coast `decal=false`,
Previous restores bolt, `list`, `select 18` → wild `decal=false`, Escape. Strip on
the select-1 frame byte-identical to 0.1.6 (`CELL0=1476 CELL1=792 CELL2=801
CELL3=792`); bands on the select-18 frame **`RIGHT_TEXT=0 LEFT_TEXT=0`**.
Counterfactual `SELFTEST=1` (`e2e-selftest-0.1.7.log`) asserts the bolt detail still
reports `decal=unknown` and ends **FAIL + EXIT:1**. Both screenshots opened with
`read` agree with the parse: the detail ends `name=Bolt decal=false` (wild likewise),
status `recipes=18`, rows and the four-icon strip inside the panel; vision and
parsed pixels agree, no disagreement. Gates: `check-e2e-logs.py
smithingtemplateviewer --strict` and `check-slice.py smithingtemplateviewer
--strict` exit 0 (slice report).

Changelog 0.1.7: reference trim patterns resolve their registry value at load via
`Host::resource(ServerData, "<ns>:trim_pattern/<path>.json")` — bolt/coast/wild now
report their actual `decal=false` instead of `decal=unknown`; inline patterns and
all other labels unchanged; an unreadable pattern file still reports
`decal=unknown`.

## 21. Next slice

**Family:** in-game proof for mod-added trim recipes with inline patterns — the
load path has read mod-added `SmithingTrim` rules since 0.1.3 and unit tests carry
an example inline wave, but every in-game leg so far saw only vanilla reference
patterns, so the inline path (unchanged by 0.1.7's resolution) is unproved in game.

**Exact gap line:** §7 "mod-added trim recipes (no vanilla recipe readback at this
pin)" — the readback half is stale (0.1.3 reads the live table), but no game leg
has loaded a mod-added recipe: gate first on a scratch content package
(`example:wave` smithing-trim recipe with an inline pattern object, `decal:true`)
loading through the launcher dev-mod path beside this package.

**Why it fits the tier:** still `client-ui`/`client` — the same `recipes_of_type`
load, the same pure detail pane and parsed `ctl ui` label; no new surface, the
content is harness-only scratch data.

**In-game assertion (concrete):** with the wave content loaded, `open` parses
`recipes=19`, selecting the wave row reads `name=Wave decal=true` in `ctl ui`
(inline unchanged) while bolt still reads `decal=false`; a `SELFTEST=1` leg
asserting the wave row reports `decal=false` must end `EXIT:1`. If the gate finds
the dev-mod recipe does not enumerate, report `blocked(dev-mod-recipe-load)` with
the citation and ship no version.
