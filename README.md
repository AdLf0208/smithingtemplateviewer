# Smithing Template Viewer — Horizon port

A clean-room Rust rewrite of Buuz135's `smithingtemplateviewer` 1.0.4
(MIT) for Horizon at SDK pin `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`.

The artefact is a client-only JEI/EMI recipe-viewer category named **Smithing
Trim Viewer**: it collects vanilla `minecraft:smithing_trim` recipes and shows
what each smithing template's trim looks like on armour. Horizon has no JEI or
EMI plugin surface, so this port presents the same data in a mod-owned screen:

- `/smithingtemplateviewer open` opens the viewer over the world;
- the screen lists the loaded trim recipes (template, base armour, material,
  result), draws the four item icons, and carries each recipe's parsed ids in
  widget labels that `horizon-ctl ui` reads back;
- the detail pane expands the selected row into a `base -> result` preview with
  the trim pattern's human-readable name and its decal flag, built from the
  vanilla pattern's inline definition (`RecipeTrimPattern::Inline`);
- `< Previous` / `Next >` (or `/smithingtemplateviewer next|prev`) cycle the
  selection; `/smithingtemplateviewer status` prints counts and all five ids.

The complete corresponding source is this package: `src/runtime.rs` holds the
pure rules and `src/lib.rs` is the one `impl mod_api::Hooks`. The three MIT
locale files from the jar are carried verbatim under `assets/`.

The GUI buttons texture from the jar is **not** carried: the mod-owned screen
draws plain widgets and item icons, and a rendered sprite has no parsed readback
that could serve as evidence.

Licence: MIT (the original mod's own `neoforge.mods.toml` says `license = "MIT"`).
Publication still requires the Horizon maintainer's approval.
