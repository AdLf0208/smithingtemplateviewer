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

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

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
| armour trim preview (`GuiGraphics` + `buttons.png`) | **tested** (0.1.1 detail pane, 0.1.2 rows) | `ctl ui` detail label carries `preview=<base>-><result>` and `name=<Pattern>`; the rendered frame shows the panel, both arrows and the numbered rows; the texture sprite itself is still not carried (plain widgets instead) — a documented deviation, not a gap |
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
§5 preview row keeps its "texture sprite not carried" deviation.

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

## 13. Next slice

**Family:** the viewer's panel layout — clip and wrap the row/status/detail labels to the 380 px panel (and
add a scroll offset for rows past the visible area), so nothing is drawn outside the frame.

**Exact gap line:** §11 "In that same frame the row text and the two wide label buttons overflow the 380 px
panel and bleed past its right edge onto the world."

**Why it fits the tier:** still `client-ui`/`client` — pure `ScreenRenderPost` drawing plus a pure
`runtime` wrap/offset rule that unit-tests without the game; no world state, no new API surface.

**In-game assertion (concrete):** on the 427×240 offscreen GUI with `select 18`, take `ctl screenshot` and
assert no non-panel pixel colour appears in a 2 px band immediately right of the panel's right edge
(parsed from the decoded PNG), while `ctl ui` still reports the full untruncated label; a `SELFTEST=1` leg
that asserts the band *is* occupied (today's behaviour) must end `EXIT:1`.
