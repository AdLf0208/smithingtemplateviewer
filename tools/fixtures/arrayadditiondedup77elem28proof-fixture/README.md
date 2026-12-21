# arrayadditiondedup77elem28proof fixture (harness-only, never shipped)

Scratch content package `example` carrying one mod-added smithing-trim
recipe, `data/example/recipe/arrayadditiondedup77elem28.json`, plus its
present, parseable registry file,
`data/example/trim_pattern/arrayadditiondedup77elem28.json`. Loaded by
`tools/e2e.sh` with `ARRAYADDITIONDEDUP77ELEM28=1` via `--dev-mod <folder>`
beside the launcher-export game; every sibling fixture is NOT loaded in
arrayadditiondedup77elem28 legs (all fixture flags are mutually exclusive
in the harness).

## Gate derivation - seventy-seven-element array (dedup-skip at tail[28] + seventy-five appends) in the addition slot

Full derivation in `arrayadditiondedup77elem28proof-gate-7ec3f5b.log`
(EXIT:0). Trim slots parse through `Ingredient::parse` (`stations.rs:713`
template, `:714` base, `:715` addition) into `walk_resolved`. The
`flat([...])` array arm (`ingredient_parser.rs:149`) processes elements in
array order through `add()` (`:124-146`):
- element 1 `#minecraft:trimmable_armor` pushes its 29 recursively-resolved
  members first via `:141` (`leather_boots` at tail[0], `turtle_helmet` at
  tail[28], the last index - re-derived from the prepared files this slice);
- element 2 `minecraft:turtle_helmet` is already a tail member, so the
  `:142` `Some(_) => {}` dedup-skip fires silently (`list.contains`;
  `valid`/`named` stay true, so `(valid && named).then(flat(list))` `:155`
  still returns `Some`);
- elements 3-77 are all absent from the 29-member tail (re-derived,
  including the 77th `minecraft:golden_hoe` (and the 76th `minecraft:golden_shovel`, the 75th `minecraft:iron_shovel`, the 74th `minecraft:diamond_hoe`, the 73rd `minecraft:stone_shovel`, the 72nd `minecraft:wooden_axe`, the 71st `minecraft:wooden_pickaxe`), whose prepared item
  definition and model exist), so `:141` appends them at `order[29]` to
  `order[103]`. Order ends at 104 members, `order.first()=minecraft:leather_boots`.

`slot_label` at the addition call takes `order.first()=minecraft:leather_boots`
(`src/lib.rs:36-38`, addition call `:217`); `result = base`
(`LoadedTrim::entry`, `runtime.rs:414-422`), so result/preview keep the
vanilla base tag. Sort `(template, base, material, ...)`: same bolt template
and same base tag as vanilla bolt, material `minecraft:leather_boots` sorts
after `#minecraft:trim_materials`, so row 1 is vanilla bolt, the fixture is
row 2 and wild is row 19; `recipes=19` is verified at `open` before any
label assertion.

Discrimination: the seventy-six-element addition shape ends at 103 members with
no `order[103]=minecraft:golden_hoe`; seventy-six-element template/base
shapes differ by slot. Only the exact seventy-seven-element array in the
addition slot is accepted by the harness guard.

## The recipe - seventy-seven-element array-form addition

- `template` = `"minecraft:bolt_armor_trim_smithing_template"` (plain string).
- `base` = `"#minecraft:trimmable_armor"` (vanilla tag string).
- `addition` = the seventy-seven-element JSON array `[#minecraft:trimmable_armor, minecraft:turtle_helmet, minecraft:iron_ingot, minecraft:stick, minecraft:apple, minecraft:stone, minecraft:dirt, minecraft:gravel, minecraft:oak_planks, minecraft:cobblestone, minecraft:brick, minecraft:sand, minecraft:flint, minecraft:clay, minecraft:paper, minecraft:gold_ingot, minecraft:emerald, minecraft:diamond, minecraft:netherite_ingot, minecraft:ender_pearl, minecraft:blaze_rod, minecraft:ghast_tear, minecraft:phantom_membrane, minecraft:purple_dye, minecraft:orange_dye, minecraft:lime_dye, minecraft:yellow_dye, minecraft:blue_dye, minecraft:white_dye, minecraft:pink_dye, minecraft:gray_dye, minecraft:light_blue_dye, minecraft:red_dye, minecraft:green_dye, minecraft:black_dye, minecraft:brown_dye, minecraft:cyan_dye, minecraft:magenta_dye, minecraft:light_gray_dye, minecraft:copper_ingot, minecraft:iron_nugget, minecraft:gold_nugget, minecraft:echo_shard, minecraft:heart_of_the_sea, minecraft:nautilus_shell, minecraft:prismarine_shard, minecraft:rabbit_foot, minecraft:ender_eye, minecraft:breeze_rod, minecraft:amethyst_shard, minecraft:golden_apple, minecraft:enchanted_golden_apple, minecraft:nether_star, minecraft:elytra, minecraft:dragon_breath, minecraft:bone, minecraft:egg, minecraft:arrow, minecraft:feather, minecraft:coal, minecraft:charcoal, minecraft:gunpowder, minecraft:flint_and_steel, minecraft:iron_axe, minecraft:stone_axe, minecraft:wooden_sword, minecraft:shield, minecraft:iron_sword, minecraft:stone_sword, minecraft:stone_pickaxe, minecraft:wooden_pickaxe, minecraft:diamond_hoe, minecraft:iron_shovel, minecraft:golden_shovel, minecraft:golden_hoe]`
  in that order (element 71 `minecraft:wooden_pickaxe`, element 72 `minecraft:wooden_axe`, element 73 `minecraft:stone_shovel`, element 74 `minecraft:diamond_hoe`, element 75 `minecraft:iron_shovel`, element 76 `minecraft:golden_shovel`, element 77 `minecraft:golden_hoe`).
- `pattern` = `"example:arrayadditiondedup77elem28"` - a string parsed to
  `RecipeTrimPattern::Reference`; the viewer resolves it through the
  registry file, which carries `decal: true` (section 20).

## Expected labels, sort, strip (derived before playing)

- Detail verbatim:
  `template=minecraft:bolt_armor_trim_smithing_template base=#minecraft:trimmable_armor material=minecraft:leather_boots pattern=example:arrayadditiondedup77elem28 result=#minecraft:trimmable_armor preview=#minecraft:trimmable_armor->#minecraft:trimmable_armor name=Arrayadditiondedup77elem28 decal=true`.
- Strip (selected fixture row): cell 0 bolt template itself (1476);
  cell 1 `#minecraft:trimmable_armor` tag representative
  `minecraft:chainmail_boots` (792, derived as the first sorted member);
  cell 2 `minecraft:leather_boots` itself (792, the derived addition
  label); cell 3 the base tag representative (result = base, 792);
  bands 0 (section 16).
- `SELFTEST=1` asserts the concrete-first/third-element form
  `material=minecraft:iron_ingot`; that must FAIL (`EXIT:1`).

`tools/e2e.sh` loads this folder via `--dev-mod <folder>` when
`ARRAYADDITIONDEDUP77ELEM28=1`. Without it the same harness sees
`recipes=18`. `horizon-mod.toml.in` is materialised to `horizon-mod.toml`
by the harness (the packer refuses a nested `.toml`); nothing here is
packed into the shipped `.hmod`.
