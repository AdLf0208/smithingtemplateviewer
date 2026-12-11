# Validation

## 0.1.7 — trim-pattern registry values resolved via `resource()` (2026-12-11)

Validated on Linux against Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`. Every cargo step ran through
`ports/tools/build-slot.sh` (forwarded; `BUILD_LOCAL` unset — scoped local steps: none); the game
was built by `ports/tools/launcher-game.sh run smithingtemplateviewer --rebuild` (which leases its
e2e leg through `build-slot.sh` internally).

Resolution rule (stated before coding/playing): a `Reference` pattern resolves through the winning
`trim_pattern/<path>.json` server-data file (`Host::resource`); its `decal` and `description`
attach, inline patterns are unchanged, and any unreadable/decal-less file keeps `decal=unknown`.
All 18 prepared vanilla pattern files measure `decal=false` (the harness asserts bolt/coast/wild).

| Check | Command | Result |
|---|---|---|
| Trim-registry gate | grep SDK surface/api-source + pin crates per candidate handle | `Host::resource(ServerData,…)` PRESENT (`host/resources.rs:8-20`; pin impl `native_resources.rs:13-37` reads the game's own data); `registry_entry` identifiers-only and datapack reads mod-declared-only still bind — `trimregistry-gate.log` |
| Unit tests, red | `cargo test --offline` with resolution tests against stubs | `FAILED. 24 passed; 2 failed`, exit 101 (`trimregistry-test-red.log`) |
| Unit tests | `cargo test --offline` | **26 passed** (was 24), 0 failed, exit 0 |
| Lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | exit 0 (four re-wraps applied locally, re-checked green) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` twice | exit 0 both, `cmp`-identical, **27,534 B**, SHA-256 `c7acf28f0452dbc5d677083b9b6ae26cb5a5c380b8b59e85600115a4f9733bc4`, 10 entries, no packed `Cargo.lock` |
| Registry check | `cargo horizon-mod check` (`HORIZON_SDK_BASE` set) | `smithingtemplateviewer 0.1.7 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, exit 0 |
| Pinned build | `cargo horizon-mod fits … --build 11cd4438…` | `11cd443  made for`, exit 0 |
| SDK gate | `verify-sdk-package.py smithingtemplateviewer` | 1/1 |
| In game, default | `launcher-game.sh run smithingtemplateviewer --rebuild` (`Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`) | `recipes=18`, select-1 detail `name=Bolt decal=false`, next/Previous, `list`, `select 18` → `name=Wild decal=false`, Escape; **PASS + EXIT:0** |
| Icon strip assertion | stdlib PNG parse in `tools/e2e.sh` on the select-1 frame | `CELL0=1476 CELL1=792 CELL2=801 CELL3=792` (byte-identical to 0.1.6 — strip unchanged) |
| Band assertion | same harness, 2 px bands at GUI x=[403,405) and [21,23), y=[33,232), on the select-18 frame | `RIGHT_TEXT=0 LEFT_TEXT=0` |
| In game, counterfactual | `SELFTEST=1 … launcher-game.sh run smithingtemplateviewer` | asserts bolt detail still `decal=unknown` → `FAIL: SELFTEST: the bolt detail no longer reports decal=unknown…` + **EXIT:1** |
| Screenshots | `ctl screenshot` (select 1 + select 18) opened with `read` | select 1 detail ends `name=Bolt decal=false`, strip bolt/boots/shard/boots; select 18 `name=Wild decal=false` — both agree with the parsed counts and `ctl ui` |
| Log gate | `check-e2e-logs.py smithingtemplateviewer --strict` | exit 0 (see slice report) |
| Slice gate | `check-slice.py smithingtemplateviewer --strict` | exit 0 (see slice report) |

Evidence: `ports/_shared/evidence/smithingtemplateviewer/trimregistry-*.log`, `e2e-0.1.7.log`,
`e2e-selftest-0.1.7.log`, and
`ports/_shared/evidence/smithingtemplateviewer-e2e/e2e-0.1.7-select1.png` /
`e2e-0.1.7-viewer.png`.

---

## 0.1.6 — representative icons for tag slots (2026-12-11)

Validated on Linux against Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`. Every cargo step ran through
`ports/tools/build-slot.sh` (forwarded; `BUILD_LOCAL` unset — scoped local steps: none); the game
was built by `ports/tools/launcher-game.sh run smithingtemplateviewer --rebuild` (which leases its
e2e leg through `build-slot.sh` internally).

Representative-choice rule (stated before coding/playing): first sorted member — the
lexicographically smallest concrete (non-`#`) member of the loaded ingredient; a concrete slot
represents itself; an empty/unknown tag leaves the cell empty. Expected from the loaded 26.3 tag
data: `#minecraft:trimmable_armor` (29 members, nested foot/leg/chest/head armor tags) →
`minecraft:chainmail_boots`; `#minecraft:trim_materials` (11 members) →
`minecraft:amethyst_shard`; result (the base tag) → `minecraft:chainmail_boots`.

| Check | Command | Result |
|---|---|---|
| Tag-membership gate + measure | grep pin SDK `Ingredient`/`Tags`; expand prepared 26.3 tag files | Loaded `Ingredient.items`/`order` carry concrete expanded members (`item/crafting.rs:32-54`; pin `crafting/ingredient.rs:252-282` expands tags via `item_tag_order`) — PASS, no `blocked(<symbol>)`; representatives above — `tagicons-gate-measure.log` |
| Unit tests, red | `cargo test --offline` with representative/icon-cell tests against stubs | `FAILED. 21 passed; 3 failed`, exit 101 (`tagicons-test-red.log`) |
| Unit tests | `cargo test --offline` | **24 passed** (was 21), 0 failed, exit 0 |
| Lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | exit 0 (two multi-line calls re-wrapped to rustfmt form) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` twice | exit 0 both, `cmp`-identical, **26,307 B**, SHA-256 `f8bd3633cacdc0d71a9dee133976b0c5a995e7ef0cad4026289d580208d99830`, 10 entries, no packed `Cargo.lock` |
| Registry check | `cargo horizon-mod check` (`HORIZON_SDK_BASE` set) | `smithingtemplateviewer 0.1.6 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, exit 0 |
| Pinned build | `cargo horizon-mod fits … --build 11cd4438…` | `11cd443  made for`, exit 0 |
| SDK gate | `verify-sdk-package.py smithingtemplateviewer` | 1/1 |
| In game, default | `launcher-game.sh run smithingtemplateviewer --rebuild` (`Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`) | `recipes=18`, detail `name=Bolt decal=unknown`, next/Previous, `list`, `select 18`, Escape; **PASS + EXIT:0** |
| Icon strip assertion | stdlib PNG parse in `tools/e2e.sh` on the select-1 frame: non-panel pixels per strip cell, GUI cell0 [33,206,16,16] at 20 px pitch (PNG scale 3), panel fill `(18,20,24)` | `CELL0=1476 CELL1=792 CELL2=801 CELL3=792 STRIP_OTHER_CELLS=2385` (template count byte-identical to 0.1.5's 1476; cells 1–3 carry chainmail boots / amethyst shard / chainmail boots) |
| Band assertion | same harness, 2 px bands at GUI x=[403,405) and [21,23), y=[33,232), on the select-18 frame | `RIGHT_TEXT=0 LEFT_TEXT=0` |
| In game, counterfactual | `SELFTEST=1 … launcher-game.sh run smithingtemplateviewer` | asserts cells 1–3 empty → `FAIL: SELFTEST: strip cells 1-3 are occupied…` + **EXIT:1** |
| Screenshots | `ctl screenshot` (select 1 + select 18) opened with `read` | select 1: bolt template icon, chainmail-boots pair, purple amethyst shard, boots pair in the strip; select 18: wild template icon with the same three representatives — both agree with the parsed per-cell counts and `ctl ui` |
| Log gate | `check-e2e-logs.py smithingtemplateviewer --strict` | `logs=14 ok=14 missing-exit=0 bad-exit=0`, exit 0 |
| Slice gate | `check-slice.py smithingtemplateviewer --strict` | exit 0 (see slice report) |

Evidence: `ports/_shared/evidence/smithingtemplateviewer/tagicons-*.log`, `e2e-0.1.6.log`,
`e2e-selftest-0.1.6.log`, and
`ports/_shared/evidence/smithingtemplateviewer-e2e/e2e-0.1.6-select1.png` /
`e2e-0.1.6-viewer.png`.

---

## 0.1.5 — item-preview icons in frame (2026-12-11)

Validated on Linux against Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`. Every cargo step ran through
`ports/tools/build-slot.sh` (forwarded; `BUILD_LOCAL` unset — scoped local steps: none); the game
was built by `ports/tools/launcher-game.sh run smithingtemplateviewer --rebuild` (which leases its
e2e leg through `build-slot.sh` internally).

| Check | Command | Result |
|---|---|---|
| Icon-surface gate + measure | grep pin `host/draw.rs`/`host/items.rs`; measure 240 px frame from lib constants + 0.1.4 log | `DrawContext::item(ItemKey,[f32;2],f32)` (`draw.rs:76`), `item_model` (`draw.rs:45`), `Host::item_key` (`items.rs:22`) — PASS; existing 24 px icons ended at GUI y=242 (panel bottom 232), skipped — `icons-gate-measure.log` |
| Unit tests, red | `cargo test --offline` with icon-layout tests against stubs | `FAILED. 18 passed; 3 failed`, exit 101 (`icons-test-red.log`) |
| Unit tests | `cargo test --offline` | **21 passed** (was 18), 0 failed, exit 0 |
| Lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings (one collapsible-if found and fixed) |
| Formatting | `cargo fmt --check` | exit 0 |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` twice | exit 0 both, `cmp`-identical, **24,516 B**, SHA-256 `55f775e7cf3440c14bc7545dcf057cebab14c49f90f90879eaa67acd815b1fbe`, 10 entries, no packed `Cargo.lock` |
| Registry check | `cargo horizon-mod check` (`HORIZON_SDK_BASE` set) | `smithingtemplateviewer 0.1.5 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, exit 0 |
| Pinned build | `cargo horizon-mod fits … --build 11cd4438…` | `11cd443  made for`, exit 0 |
| SDK gate | `verify-sdk-package.py smithingtemplateviewer` | 1/1 |
| In game, default | `launcher-game.sh run smithingtemplateviewer --rebuild` (`Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`) | `recipes=18`, detail `name=Bolt decal=unknown`, next/Previous, `list`, `select 18`, Escape; **PASS + EXIT:0** |
| Icon strip assertion | stdlib PNG parse in `tools/e2e.sh` on the select-1 frame: non-panel pixels in strip cell 0, GUI [33,206,16,16] (PNG scale 3: x[99,147) y[618,666)), panel fill `(18,20,24)` | `STRIP_TEMPLATE=1476 STRIP_OTHER_CELLS=0` (template cell occupied; base/material/result tag cells empty) |
| Band assertion | same harness, 2 px bands at GUI x=[403,405) and [21,23), y=[33,232), on the select-18 frame | `RIGHT_TEXT=0 LEFT_TEXT=0` |
| In game, counterfactual | `SELFTEST=1 … launcher-game.sh run smithingtemplateviewer` | asserts the bolt strip is empty → `FAIL: SELFTEST: the bolt icon strip is occupied…` + **EXIT:1** |
| Screenshots | `ctl screenshot` (select 1 + select 18) opened with `read` | select 1: bolt template icon bottom-left inside the panel, rows `1/18` green + `2/18` above it; select 18: wild template icon, rows `17/18`/`18/18` — both agree with the parsed strip/band counts and `ctl ui` |
| Log gate | `check-e2e-logs.py smithingtemplateviewer --strict` | `logs=12 ok=12 missing-exit=0 bad-exit=0`, exit 0 |
| Slice gate | `check-slice.py smithingtemplateviewer --strict` | exit 0 (see slice report) |

Evidence: `ports/_shared/evidence/smithingtemplateviewer/icons-*.log`, `e2e-0.1.5.log`,
`e2e-selftest-0.1.5.log`, and
`ports/_shared/evidence/smithingtemplateviewer-e2e/e2e-0.1.5-select1.png` /
`e2e-0.1.5-viewer.png`.

---

## 0.1.4 — panel layout: wrap/clip + scroll offset (2026-12-11)

Validated on Linux against Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`. Every cargo step ran through
`ports/tools/build-slot.sh` (forwarded; `BUILD_LOCAL` unset — scoped local steps: none); the game
was built by `ports/tools/launcher-game.sh --rebuild` (bounded retries while another agent's
native-build held the launcher lock; no step ran locally).

| Check | Command | Result |
|---|---|---|
| Measure first | parse the 0.1.3 PNG + read panel code and pin `DrawContext` | panel 380 px verified (GUI x 23..403); right bleed at the six row lines; left fragments are wrapped chat HUD; `text_width` + `push_clip`/`pop_clip` present — `layout-measure-0.1.4.log` |
| Unit tests, red | `cargo test --offline` with wrap/clip/scroll tests against stubs | `FAILED. 13 passed; 5 failed`, exit 101 (`layout-test-red.log`) |
| Unit tests | `cargo test --offline` | **18 passed**, 0 failed, exit 0 |
| Lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | exit 0 |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` twice | exit 0 both, `cmp`-identical, **22,474 B**, SHA-256 `49f7957f9652e0a8fdedbd1e6ed11ac019860ada4c2f21d81a8d8ba12f2fc99c`, 10 entries, no packed `Cargo.lock` |
| Registry check | `cargo horizon-mod check` (`HORIZON_SDK_BASE` set) | `smithingtemplateviewer 0.1.4 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, exit 0 |
| Pinned build | `cargo horizon-mod fits … --build 11cd4438…` | `11cd443  made for`, exit 0 |
| SDK gate | `verify-sdk-package.py smithingtemplateviewer` | 1/1 |
| In game, default | `launcher-game.sh run` (`Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`) | `recipes=18`, `select 18` → `selected=18/18 … pattern=minecraft:wild`, detail `name=Wild decal=unknown`, Escape closes; **PASS + EXIT:0** |
| Band assertion | stdlib PNG parse in `tools/e2e.sh`: text-coloured pixels in the 2 px bands at GUI x=[403,405) and [21,23), y=[33,232) | `RIGHT_TEXT=0 LEFT_TEXT=0` (0.1.3 frame: 54/204 by the same definition) |
| In game, counterfactual | `SELFTEST=1 … launcher-game.sh run` | asserts the right band is occupied → `FAIL: SELFTEST: the right-edge band is empty…` + **EXIT:1** |
| Screenshot | `ctl screenshot` opened with `read` | opaque panel; title strip; arrows; 5-line detail ending `name=Wild decal=unknown`; 4-line status; rows `17/18`, green `18/18` clipped inside — agrees with the parsed bands and `ctl ui` |
| Log gate | `check-e2e-logs.py smithingtemplateviewer --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0`, exit 0 |
| Slice gate | `check-slice.py smithingtemplateviewer --strict` | exit 0 (see slice report) |

Evidence: `ports/_shared/evidence/smithingtemplateviewer/layout-*.log`, `e2e-0.1.4.log`,
`e2e-selftest-0.1.4.log`, and
`ports/_shared/evidence/smithingtemplateviewer-e2e/e2e-0.1.4-viewer.png`.

---

## 0.1.3 — reviewer fix: runtime-loaded vanilla data (2026-12-11)

Validated on Linux against the pinned SDK of Horizon
`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`), game 26.3,
`api = "0.2"`. Every cargo step ran through `ports/tools/build-slot.sh` (forwarded to the
remote runner; `BUILD_LOCAL` unset for all steps — scoped local steps: none) with
`CARGO_INCREMENTAL=0`; the game was built by `ports/tools/launcher-game.sh`.

This file is what the package receipt (`RECEIPT.md`, generated by
`var/autopilot/publish.py`) points to: the publisher copies `VALIDATION.md` into the
author repo from its `FILES` list (`var/autopilot/publish.py:19-21`, receipt text at
`:145-154`), so it travels with the published source even though it is not packed inside
the `.hmod` itself (10 entries; see the package row below).

| Check | Command | Result |
|---|---|---|
| Surface gate | grep `surface.json` + SDK api-source at the pin for `recipes_of_type`, `RecipeTrimPattern`, trim-pattern registry reads | `recipes_of_type("minecraft:smithing")` + `RecipeRule::SmithingTrim` present; Reference registry values absent — evidence `reviewerfix-gate.log` (see notes §13) |
| Unit tests, red | `cargo test --offline` with the loaded-record tests against stub rules | `FAILED. 13 passed; 3 failed`, exit 101 (`reviewerfix-test-red.log`) |
| Unit tests | `cargo test --offline` | **13 passed**, 0 failed, exit 0 |
| Lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | exit 0 |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` twice | exit 0 both, `cmp`-identical (`REBUILD_IDENTICAL`), **18,532 B**, SHA-256 `0cc6b466e46eb73a4a71b53010052f19084ebd7add2bc360e346bea489c8984c`, 10 entries, **no packed `Cargo.lock`** (both builds delete the lock first; none is regenerated in the port tree) |
| Registry check | `cargo horizon-mod check smithingtemplateviewer.hmod` (`HORIZON_SDK_BASE` set) | `smithingtemplateviewer 0.1.3 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, exit 0 |
| Pinned build | `cargo horizon-mod fits smithingtemplateviewer.hmod --build 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` | `11cd443  made for`, exit 0 |
| SDK gate | `python3 ports/tools/verify-sdk-package.py smithingtemplateviewer` | 1/1, including "no packed Cargo.lock" and "package matches the tree" |
| In game, default | `ports/tools/launcher-game.sh run smithingtemplateviewer` (`Compiling smithingtemplateviewer (1 of 1)`, `--offscreen`) | `recipes=18`, `select 18` → `selected=18/18 … pattern=minecraft:wild`, detail `name=Wild decal=unknown`, Escape closes; **PASS + EXIT:0** |
| In game, counterfactual | `SELFTEST=1 … launcher-game.sh run smithingtemplateviewer` | `FAIL: SELFTEST: the inverted assertion is alive; the old label is gone` + **EXIT:1** |
| Screenshot | `ctl screenshot` opened with `read` | panel shows "Smithing Trim Viewer", `< Previous` / `Next >`, detail ending `name=Wild decal=unknown`, status `recipes=18 selected=18/18`, rows `1/18 bolt` … `5/18 flow` — agrees with the parsed `ctl ui` set. The §11 text-overflow defect is still present (label text bleeds past the panel edge); recorded in notes §13, not claimed fixed |
| Log gate | `python3 ports/tools/check-e2e-logs.py smithingtemplateviewer --strict` | `logs=8 ok=8 missing-exit=0 bad-exit=0`, exit 0 |
| Slice gate | `python3 ports/tools/check-slice.py smithingtemplateviewer --strict` | exit 0 (see notes §13) |

Evidence: `ports/_shared/evidence/smithingtemplateviewer/reviewerfix-*.log`,
`e2e-0.1.3.log`, `e2e-selftest-0.1.3.log`, and
`ports/_shared/evidence/smithingtemplateviewer-e2e/e2e-0.1.3-viewer.png`.

Per-item verdict on the PR #1916 review (notes §13): item 4 (Mojang data) — the 18
`VANILLA_TRIMS` recipes are now read at runtime from the loaded game data, and the
`PATTERN_DETAILS` table is gone; a `Reference` pattern's registry *value* (description,
decal) has no mod-facing read at this pin, so its name derives from its id and its decal
reports `unknown` — `blocked(trim-pattern-registry-value)`. Item 7 (missing
`VALIDATION.md`) — added here.
