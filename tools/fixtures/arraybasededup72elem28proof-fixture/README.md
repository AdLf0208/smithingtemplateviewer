# arraybasededup72elem28proof fixture (harness-only, never shipped)

Scratch content package `example` carrying one mod-added smithing-trim
recipe, `data/example/recipe/arraybasededup72elem28.json`, plus its present,
parseable registry file, `data/example/trim_pattern/arraybasededup72elem28.json`.
Loaded by `tools/e2e.sh` with `ARRAYBASEDEDUP72ELEM28=1` via `--dev-mod <folder>`
beside the launcher-export game; every sibling fixture is NOT loaded in
arraybasededup72elem28 legs (all fixture flags are mutually exclusive in the
harness).

## Gate derivation — seventy-two-element array (dedup-skip at tail[28] + seventy appends) in the base slot

Full derivation in `arraybasededup72elem28proof-gate.log` (EXIT:0). Trim slots
parse through `Ingredient::parse` (`stations.rs:713` template; base `:714`;
addition `:715`) into `walk_resolved`. The `flat([...])` array arm
(`ingredient_parser.rs:149`) processes elements in array order through
`add()` (`:124-146`): element 1 `#minecraft:trimmable_armor` strips `#` and
pushes its 29 recursively-resolved members first via `:141` (first
`minecraft:leather_boots` at tail[0], `minecraft:turtle_helmet` at tail[28],
the last index — all re-derived from the prepared tag files this slice);
element 2 `minecraft:turtle_helmet` is already a tail member, so the `:142`
`Some(_) => {}` dedup-skip fires silently via `list.contains` (`valid`/`named`
stay true, so `(valid && named).then(flat(list))` `:155` still returns
`Some`); elements 3-72 (`iron_ingot`, `stick`, `apple`, `stone`, `dirt`,
`gravel`, `oak_planks`, `cobblestone`, `brick`, `sand`, `flint`, `clay`,
`paper`, `gold_ingot`, `emerald`, `diamond`, `netherite_ingot`, `ender_pearl`,
`blaze_rod`, `ghast_tear`, `phantom_membrane`, `purple_dye`, `orange_dye`,
`lime_dye`, `yellow_dye`, `blue_dye`, `white_dye`, `pink_dye`, `gray_dye`,
`light_blue_dye`,
`red_dye`,
`green_dye`,
`black_dye`, `brown_dye`, `cyan_dye`, `magenta_dye`, `light_gray_dye`, `copper_ingot`, `iron_nugget`, `gold_nugget`, `echo_shard`, `heart_of_the_sea`, `nautilus_shell`, `prismarine_shard`, `rabbit_foot`, `ender_eye`, `breeze_rod`, `amethyst_shard`, `golden_apple`, `enchanted_golden_apple`, `nether_star`, `elytra`, `dragon_breath`, `bone`, `egg`, `arrow`, `feather`, `coal`, `charcoal`, `gunpowder`, `flint_and_steel`, `iron_axe`, `stone_axe`, `wooden_sword`, `shield`, `iron_sword`, `stone_sword`, `stone_pickaxe`, `wooden_pickaxe`, `wooden_axe`)
are all absent from the 29-member tail (`echo_shard` absence re-derived this
slice (`wooden_axe_in_tail=False` / `wooden_axe_tail_index=-1`; `wooden_pickaxe_in_tail=False` / `wooden_pickaxe_tail_index=-1`; `stone_pickaxe_in_tail=False` / `stone_pickaxe_tail_index=-1`; `stone_sword_in_tail=False` / `stone_sword_tail_index=-1`; `iron_sword_in_tail=False` / `iron_sword_tail_index=-1`; `shield_in_tail=False` / `shield_tail_index=-1`; `wooden_sword_in_tail=False` / `wooden_sword_tail_index=-1`; `stone_axe_in_tail=False` / `stone_axe_tail_index=-1`; `iron_axe_in_tail=False` / `iron_axe_tail_index=-1`; `flint_and_steel_in_tail=False` / `flint_and_steel_tail_index=-1`; `gunpowder_in_tail=False` / `gunpowder_tail_index=-1`; `charcoal_in_tail=False` / `charcoal_tail_index=-1`; `coal_in_tail=False` / `coal_tail_index=-1`; `feather_in_tail=False` / `feather_tail_index=-1`; `arrow_in_tail=False` / `arrow_tail_index=-1`; `egg_in_tail=False` / `egg_tail_index=-1`; `bone_in_tail=False` / `bone_tail_index=-1`; `dragon_breath_in_tail=False` / `dragon_breath_tail_index=-1`; `elytra_in_tail=False` / `elytra_tail_index=-1`; `nether_star_in_tail=False` / `nether_star_tail_index=-1`; `enchanted_golden_apple_in_tail=False` / `enchanted_golden_apple_tail_index=-1`; `golden_apple_in_tail=False` / `golden_apple_tail_index=-1`; `amethyst_shard_in_tail=False` / `amethyst_shard_tail_index=-1`; `breeze_rod_in_tail=False` / `breeze_rod_tail_index=-1`; `ender_eye_in_tail=False` / `ender_eye_tail_index=-1`; `rabbit_foot_in_tail=False` / `rabbit_foot_tail_index=-1`; `prismarine_shard_in_tail=False` / `prismarine_shard_tail_index=-1`; `nautilus_shell_in_tail=False` / `nautilus_shell_tail_index=-1`; `heart_of_the_sea_in_tail=False` / `heart_of_the_sea_tail_index=-1`; `echo_shard_in_tail=False` / `echo_shard_tail_index=-1`; `gold_nugget`
absence likewise re-derived); the tail is only
the 29 armor pieces `leather_boots`..`turtle_helmet`),
so `:141` appends them at `order[29]`…`order[98]`. The order ends at 99 members with
`order.first()=minecraft:leather_boots`.

Discrimination: the §546 seventy-one-element base shape ends at 98 members
with no `order[98]=minecraft:wooden_axe`; §550 seventy-two-element template and
§548 seventy-one-element addition shapes differ by slot.
Only the exact seventy-two-element array in the base slot is accepted by the
harness guard (`order[98]=minecraft:wooden_axe` and the base slot discriminate).

## The recipe — seventy-two-element array-form base

- `template` = `"minecraft:bolt_armor_trim_smithing_template"` (plain string).
- `base` = `["#minecraft:trimmable_armor", "minecraft:turtle_helmet", "minecraft:iron_ingot", "minecraft:stick", "minecraft:apple", "minecraft:stone", "minecraft:dirt", "minecraft:gravel", "minecraft:oak_planks", "minecraft:cobblestone", "minecraft:brick", "minecraft:sand", "minecraft:flint", "minecraft:clay", "minecraft:paper", "minecraft:gold_ingot", "minecraft:emerald", "minecraft:diamond", "minecraft:netherite_ingot", "minecraft:ender_pearl", "minecraft:blaze_rod", "minecraft:ghast_tear", "minecraft:phantom_membrane", "minecraft:purple_dye", "minecraft:orange_dye", "minecraft:lime_dye", "minecraft:yellow_dye", "minecraft:blue_dye", "minecraft:white_dye", "minecraft:pink_dye", "minecraft:gray_dye", "minecraft:light_blue_dye", "minecraft:red_dye", "minecraft:green_dye", "minecraft:black_dye", "minecraft:brown_dye", "minecraft:cyan_dye", "minecraft:magenta_dye", "minecraft:light_gray_dye", "minecraft:copper_ingot", "minecraft:iron_nugget", "minecraft:gold_nugget", "minecraft:echo_shard", "minecraft:heart_of_the_sea", "minecraft:nautilus_shell", "minecraft:prismarine_shard", "minecraft:rabbit_foot", "minecraft:ender_eye", "minecraft:breeze_rod", "minecraft:amethyst_shard", "minecraft:golden_apple", "minecraft:enchanted_golden_apple", "minecraft:nether_star", "minecraft:elytra", "minecraft:dragon_breath", "minecraft:bone", "minecraft:egg", "minecraft:arrow", "minecraft:feather", "minecraft:coal", "minecraft:charcoal", "minecraft:gunpowder", "minecraft:flint_and_steel", "minecraft:iron_axe", "minecraft:stone_axe", "minecraft:wooden_sword", "minecraft:shield", "minecraft:iron_sword", "minecraft:stone_sword", "minecraft:stone_pickaxe", "minecraft:wooden_pickaxe"]`
  — a JSON array with exactly seventy-two elements in that order (with
  `minecraft:white_dye` twenty-ninth, `minecraft:pink_dye` thirtieth,
  `minecraft:gray_dye` thirty-first, `minecraft:light_blue_dye` thirty-second,
  `minecraft:red_dye` thirty-third, `minecraft:green_dye` thirty-fourth and
  `minecraft:black_dye` thirty-fifth and
  `minecraft:brown_dye` thirty-sixth,
  `minecraft:cyan_dye` thirty-seventh,
  `minecraft:magenta_dye` thirty-eighth,
  `minecraft:light_gray_dye` thirty-ninth and
  `minecraft:copper_ingot` fortieth,
  `minecraft:iron_nugget` forty-first,
  `minecraft:gold_nugget` forty-second and
  `minecraft:echo_shard` forty-third and
  `minecraft:heart_of_the_sea` forty-fourth and
  `minecraft:nautilus_shell` forty-fifth and
  `minecraft:prismarine_shard` forty-sixth and
  `minecraft:rabbit_foot` forty-seventh and
  `minecraft:ender_eye` forty-eighth and
  `minecraft:breeze_rod` forty-ninth and
  `minecraft:amethyst_shard` fiftieth and
  `minecraft:golden_apple` fifty-first and
  `minecraft:enchanted_golden_apple` fifty-second and
  `minecraft:nether_star` fifty-third,
  `minecraft:elytra` fifty-fourth,
  `minecraft:dragon_breath` fifty-fifth,
  `minecraft:bone` fifty-sixth,
  `minecraft:egg` fifty-seventh,
  `minecraft:arrow` fifty-eighth,
  `minecraft:feather` fifty-ninth,
  `minecraft:coal` sixtieth,
  `minecraft:charcoal` sixty-first,
  `minecraft:gunpowder` sixty-second,
  `minecraft:flint_and_steel` sixty-third,
  `minecraft:iron_axe` sixty-fourth,
  `minecraft:stone_axe` sixty-fifth,
  `minecraft:wooden_sword` sixty-sixth,
  `minecraft:shield` sixty-seventh,
  `minecraft:iron_sword` sixty-eighth,
  `minecraft:stone_sword` sixty-ninth,
  `minecraft:stone_pickaxe` seventieth and
  `minecraft:wooden_pickaxe` seventy-first, `minecraft:wooden_axe` seventy-second).
- `addition` = `"#minecraft:trim_materials"` (vanilla tag string).
- `pattern` = `"example:arraybasededup72elem28"` — a string, parsed to
  `RecipeTrimPattern::Reference`; the viewer resolves it through its
  registry file, which carries `decal: true` (§20).

## Expected labels, sort, strip (derived before playing)

- `slot_label` (`src/lib.rs:32-40`, base call `:216`): the base file value is
  an array, so `as_str` (`:33-35`) misses; `order.first()` (`:36-38`) returns
  `minecraft:leather_boots` — NOT `minecraft:iron_ingot` (third element),
  NOT `minecraft:wooden_axe` (seventy-second), NOT `minecraft:wooden_pickaxe` (seventy-first), NOT `minecraft:stone_pickaxe` (seventieth), NOT `minecraft:stone_sword` (sixty-ninth), NOT `minecraft:iron_sword` (sixty-eighth), NOT `minecraft:shield` (sixty-seventh), NOT `minecraft:wooden_sword` (sixty-sixth), NOT `minecraft:stone_axe` (sixty-fifth), NOT `minecraft:iron_axe` (sixty-fourth), NOT `minecraft:flint_and_steel` (sixty-third), NOT `minecraft:gunpowder` (sixty-second), NOT `minecraft:charcoal` (sixty-first), NOT `minecraft:coal` (sixtieth), NOT `minecraft:feather` (fifty-ninth), NOT `minecraft:arrow` (fifty-eighth), NOT `minecraft:egg` (fifty-seventh), NOT `minecraft:bone` (fifty-sixth), NOT `minecraft:dragon_breath` (fifty-fifth), NOT `minecraft:elytra` (fifty-fourth), NOT `minecraft:nether_star` (fifty-third), NOT `minecraft:enchanted_golden_apple` (fifty-second), NOT `minecraft:golden_apple` (fifty-first), NOT `minecraft:amethyst_shard` (fiftieth), NOT `minecraft:breeze_rod` (forty-ninth), NOT `minecraft:ender_eye` (forty-eighth), NOT `minecraft:rabbit_foot` (forty-seventh), NOT `minecraft:prismarine_shard` (forty-sixth), NOT `minecraft:nautilus_shell` (forty-fifth), NOT `minecraft:heart_of_the_sea` (forty-fourth), NOT `minecraft:echo_shard` (forty-third), NOT `minecraft:gold_nugget` (forty-second), NOT `minecraft:iron_nugget` (forty-first), NOT `minecraft:copper_ingot` (fortieth), NOT `minecraft:light_gray_dye` (thirty-ninth), NOT `minecraft:magenta_dye` (thirty-eighth), NOT `minecraft:cyan_dye` (thirty-seventh), NOT `minecraft:brown_dye` (thirty-sixth), NOT `minecraft:black_dye` (thirty-fifth), NOT `minecraft:green_dye` (thirty-fourth), NOT `minecraft:red_dye` (thirty-third), NOT `minecraft:light_blue_dye` (thirty-second), NOT `minecraft:gray_dye`
  (thirty-first), NOT `minecraft:pink_dye` (thirtieth), NOT `minecraft:white_dye` (twenty-ninth), NOT `minecraft:turtle_helmet` (second, dedup-skipped),
  NOT `minecraft:chainmail_boots` (sorted representative), NOT the array
  text. Result = base (`src/runtime.rs:414-422`), so result/preview share
  the derived base label. Row detail verbatim:
  `template=minecraft:bolt_armor_trim_smithing_template base=minecraft:leather_boots material=#minecraft:trim_materials pattern=example:arraybasededup72elem28 result=minecraft:leather_boots preview=minecraft:leather_boots->minecraft:leather_boots name=Arraybasededup72elem28 decal=true`.
- Sort (`runtime.rs` from_loaded): same bolt template as vanilla bolt; base
  `#minecraft:trimmable_armor` < `minecraft:leather_boots`, so row 1 is
  vanilla bolt (`decal=false`), the fixture is derived row 2
  (`decal=true`), row 19 = wild; `recipes=19` (verified at `open`, before
  any label assertion).
- Strip (selected fixture row): cell 0 bolt template itself (1476); cell 1
  `minecraft:leather_boots` itself (792); cell 2 `minecraft:amethyst_shard`
  tag representative (801); cell 3 `minecraft:leather_boots` itself
  (result = base, 792); bands 0 (§16).
- `SELFTEST=1` asserts the concrete-first/third-element form
  `base=minecraft:iron_ingot`; that must FAIL (`EXIT:1`).

`tools/e2e.sh` loads this folder via `--dev-mod <folder>` when
`ARRAYBASEDEDUP72ELEM28=1`. Without it the same harness sees `recipes=18`.
This folder lives outside `ports/smithingtemplateviewer/` because the
packer rejects nested `.toml`; nothing here is packed into the shipped
`.hmod`.
