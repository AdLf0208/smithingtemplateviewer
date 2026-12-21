# arraytemplatededup78elem28proof fixture (harness-only, never shipped)

Scratch content package `example` carrying one mod-added smithing-trim
recipe, `data/example/recipe/arraytemplatededup78elem28.json`, plus its present,
parseable registry file, `data/example/trim_pattern/arraytemplatededup78elem28.json`.
Loaded by `tools/e2e.sh` with `ARRAYTEMPLATEDEDUP78ELEM28=1` via `--dev-mod <folder>`
beside the launcher-export game; every sibling fixture is NOT loaded in
arraytemplatededup78elem28 legs (all fixture flags are mutually exclusive in the
harness).

## Gate derivation — seventy-eight-element array (dedup-skip at tail[28] + seventy-six appends) in the template slot

Full derivation in `arraytemplatededup78elem28proof-gate.log` (EXIT:0).
Trim slots parse through `Ingredient::parse` (`stations.rs:713` template;
base `:714`, addition `:715`). The array arm (`ingredient_parser.rs:149`)
processes elements in array order through `add()` (`:124-146`): element 1
`#minecraft:trimmable_armor` strips `#` and pushes its 29 recursively-resolved
members first via `:141` (`minecraft:leather_boots` at tail[0],
`minecraft:iron_chestplate` at tail[18], `minecraft:turtle_helmet` at tail[28]);
element 2 `minecraft:turtle_helmet` is already a tail member at tail[28] (last
index), so the `:142` `Some(_) => {}` dedup-skip fires silently; elements 3-78
(`iron_ingot`, `stick`, `apple`, `stone`, `dirt`, `gravel`, `oak_planks`,
`cobblestone`, `brick`, `sand`, `flint`, `clay`, `paper`, `gold_ingot`,
`emerald`, `diamond`, `netherite_ingot`, `ender_pearl`, `blaze_rod`,
`ghast_tear`, `phantom_membrane`, `purple_dye`, `orange_dye`, `lime_dye`,
`yellow_dye`, `blue_dye`, `white_dye`, `pink_dye`, `gray_dye`,
`light_blue_dye`, `red_dye`, `green_dye`, `black_dye`, `brown_dye`, `cyan_dye`, `magenta_dye`, `light_gray_dye`, `copper_ingot`, `iron_nugget`, `gold_nugget`, `echo_shard`, `heart_of_the_sea`, `nautilus_shell`, `prismarine_shard`, `rabbit_foot`, `ender_eye`, `breeze_rod`, `amethyst_shard`, `golden_apple`, `enchanted_golden_apple`, `nether_star`, `elytra`, `dragon_breath`, `bone`, `egg`, `arrow`, `feather`, `coal`, `charcoal`, `gunpowder`, `flint_and_steel`, `iron_axe`, `stone_axe`, `wooden_sword`, `shield`, `iron_sword`, `stone_sword`, `stone_pickaxe`, `wooden_pickaxe`, `wooden_axe`, `stone_shovel`, `diamond_hoe`, `iron_shovel`, `golden_shovel`, `golden_hoe`, `golden_pickaxe`) are all absent from the tail
(re-derived in the gate, including the 78th element
`minecraft:golden_pickaxe_in_tail=False` / `minecraft:golden_pickaxe_tail_index=-1`
(77th element
`minecraft:golden_hoe_in_tail=False` / `minecraft:golden_hoe_tail_index=-1`
(76th element
`minecraft:golden_shovel_in_tail=False` / `minecraft:golden_shovel_tail_index=-1`
(75th `minecraft:iron_shovel_in_tail=False` / `minecraft:iron_shovel_tail_index=-1`
(74th `minecraft:diamond_hoe_in_tail=False` / `minecraft:diamond_hoe_tail_index=-1`
(73rd `minecraft:stone_shovel_in_tail=False` / `minecraft:stone_shovel_tail_index=-1`
(72nd `minecraft:wooden_axe_in_tail=False` / `minecraft:wooden_axe_tail_index=-1`
(71st `minecraft:wooden_pickaxe_in_tail=False` / `minecraft:wooden_pickaxe_tail_index=-1`
(70th `minecraft:stone_pickaxe_in_tail=False` / `minecraft:stone_pickaxe_tail_index=-1`
(69th `minecraft:stone_sword_in_tail=False` / `minecraft:stone_sword_tail_index=-1`
(68th `minecraft:iron_sword_in_tail=False` / `minecraft:iron_sword_tail_index=-1`
(67th `minecraft:shield_in_tail=False` / `minecraft:shield_tail_index=-1`
(66th `minecraft:wooden_sword_in_tail=False` / `minecraft:wooden_sword_tail_index=-1`
(65th `minecraft:stone_axe_in_tail=False` / `minecraft:stone_axe_tail_index=-1`
(64th `minecraft:iron_axe_in_tail=False` / `minecraft:iron_axe_tail_index=-1`
(63rd `minecraft:flint_and_steel_in_tail=False` / `minecraft:flint_and_steel_tail_index=-1`
(62nd `minecraft:gunpowder_in_tail=False` / `minecraft:gunpowder_tail_index=-1`
(61st `minecraft:charcoal_in_tail=False` / `minecraft:charcoal_tail_index=-1`
(60th `minecraft:coal_in_tail=False` / `minecraft:coal_tail_index=-1`
(59th `minecraft:feather_in_tail=False` / `minecraft:feather_tail_index=-1`
(58th `minecraft:arrow_in_tail=False` / `minecraft:arrow_tail_index=-1`
(57th `minecraft:egg_in_tail=False` / `minecraft:egg_tail_index=-1`
(56th `minecraft:bone_in_tail=False` / `minecraft:bone_tail_index=-1`
(55th `minecraft:dragon_breath_in_tail=False` / `minecraft:dragon_breath_tail_index=-1`
(54th `minecraft:elytra_in_tail=False` / `minecraft:elytra_tail_index=-1`
(53rd `minecraft:nether_star_in_tail=False` / `minecraft:nether_star_tail_index=-1`
(52nd `minecraft:enchanted_golden_apple_in_tail=False` / `minecraft:enchanted_golden_apple_tail_index=-1`
(51st `minecraft:golden_apple_in_tail=False` / `minecraft:golden_apple_tail_index=-1`
(50th `minecraft:amethyst_shard_in_tail=False` / `minecraft:amethyst_shard_tail_index=-1`
(49th `minecraft:breeze_rod_in_tail=False` / `minecraft:breeze_rod_tail_index=-1`
(48th `minecraft:ender_eye_in_tail=False` / `minecraft:ender_eye_tail_index=-1`
(47th `minecraft:rabbit_foot_in_tail=False` / `minecraft:rabbit_foot_tail_index=-1`
(46th `minecraft:prismarine_shard_in_tail=False` / `minecraft:prismarine_shard_tail_index=-1`
(45th `minecraft:nautilus_shell_in_tail=False` / `minecraft:nautilus_shell_tail_index=-1`
(44th `minecraft:heart_of_the_sea_in_tail=False` / `minecraft:heart_of_the_sea_tail_index=-1`
(43rd `minecraft:echo_shard_in_tail=False` / `minecraft:echo_shard_tail_index=-1`
(42nd `minecraft:gold_nugget_in_tail=False` / `minecraft:gold_nugget_tail_index=-1`
(41st `minecraft:iron_nugget_in_tail=False` / `minecraft:iron_nugget_tail_index=-1`
(40th `minecraft:copper_ingot_in_tail=False` / `minecraft:copper_ingot_tail_index=-1`
(39th `minecraft:light_gray_dye_in_tail=False` / `minecraft:light_gray_dye_tail_index=-1`
(38th `minecraft:magenta_dye_in_tail=False` / `minecraft:magenta_dye_tail_index=-1`
(37th `minecraft:cyan_dye_in_tail=False` / `minecraft:cyan_dye_tail_index=-1`
(36th `minecraft:brown_dye_in_tail=False` / `minecraft:brown_dye_tail_index=-1`
(35th `minecraft:black_dye_in_tail=False` / `minecraft:black_dye_tail_index=-1`
(34th `minecraft:green_dye_in_tail=False` / `minecraft:green_dye_tail_index=-1`, 33rd `minecraft:red_dye_in_tail=False` / `minecraft:red_dye_tail_index=-1`,
32nd `minecraft:light_blue_dye_in_tail=False`, 31st `minecraft:gray_dye_in_tail=False`,
30th `minecraft:pink_dye_in_tail=False`, 29th `minecraft:white_dye_in_tail=False`,
28th `minecraft:blue_dye_in_tail=False` likewise)), so `:141` appends them at
`order[29]` through `order[104]` (`order[54]=minecraft:blue_dye`,
`order[55]=minecraft:white_dye`, `order[56]=minecraft:pink_dye`,
`order[57]=minecraft:gray_dye`, `order[58]=minecraft:light_blue_dye`,
`order[59]=minecraft:red_dye`, `order[60]=minecraft:green_dye`, `order[61]=minecraft:black_dye`, `order[62]=minecraft:brown_dye`, `order[63]=minecraft:cyan_dye`, `order[64]=minecraft:magenta_dye`, `order[65]=minecraft:light_gray_dye`, `order[66]=minecraft:copper_ingot`, `order[67]=minecraft:iron_nugget`, `order[68]=minecraft:gold_nugget`, `order[69]=minecraft:echo_shard`, `order[70]=minecraft:heart_of_the_sea`, `order[71]=minecraft:nautilus_shell`, `order[72]=minecraft:prismarine_shard`, `order[73]=minecraft:rabbit_foot`, `order[74]=minecraft:ender_eye`, `order[75]=minecraft:breeze_rod`, `order[76]=minecraft:amethyst_shard`, `order[77]=minecraft:golden_apple`, `order[78]=minecraft:enchanted_golden_apple`, `order[79]=minecraft:nether_star`, `order[80]=minecraft:elytra`, `order[81]=minecraft:dragon_breath`, `order[82]=minecraft:bone`, `order[83]=minecraft:egg`, `order[84]=minecraft:arrow`, `order[85]=minecraft:feather`, `order[86]=minecraft:coal`, `order[87]=minecraft:charcoal`, `order[88]=minecraft:gunpowder`, `order[89]=minecraft:flint_and_steel`, `order[90]=minecraft:iron_axe`, `order[91]=minecraft:stone_axe`, `order[92]=minecraft:wooden_sword`, `order[93]=minecraft:shield`, `order[94]=minecraft:iron_sword`, `order[95]=minecraft:stone_sword`, `order[96]=minecraft:stone_pickaxe`, `order[97]=minecraft:wooden_pickaxe`, `order[98]=minecraft:wooden_axe`, `order[99]=minecraft:stone_shovel`, `order[100]=minecraft:diamond_hoe`, `order[101]=minecraft:iron_shovel`, `order[102]=minecraft:golden_shovel`, `order[103]=minecraft:golden_hoe`, `order[104]=minecraft:golden_pickaxe`). Order ends 105 members,
`order.first()=minecraft:leather_boots`.

Discrimination: the section 579 seventy-seven-element template shape ends at
104 members with no `order[104]=minecraft:golden_pickaxe`; the section 573
seventy-six-element template shape ends at 103 members; the section 581
seventy-seven-element base and section 583 seventy-seven-element addition
shapes differ by slot. The harness presence guard exact-matches the
seventy-eight-element **template** array with `turtle_helmet` second and
`golden_pickaxe` last, rejecting those siblings pre-launch.

## The recipe — seventy-eight-element array-form template

- `template` = `["#minecraft:trimmable_armor", "minecraft:turtle_helmet", "minecraft:iron_ingot", "minecraft:stick", "minecraft:apple", "minecraft:stone", "minecraft:dirt", "minecraft:gravel", "minecraft:oak_planks", "minecraft:cobblestone", "minecraft:brick", "minecraft:sand", "minecraft:flint", "minecraft:clay", "minecraft:paper", "minecraft:gold_ingot", "minecraft:emerald", "minecraft:diamond", "minecraft:netherite_ingot", "minecraft:ender_pearl", "minecraft:blaze_rod", "minecraft:ghast_tear", "minecraft:phantom_membrane", "minecraft:purple_dye", "minecraft:orange_dye", "minecraft:lime_dye", "minecraft:yellow_dye", "minecraft:blue_dye", "minecraft:white_dye", "minecraft:pink_dye", "minecraft:gray_dye", "minecraft:light_blue_dye", "minecraft:red_dye", "minecraft:green_dye", "minecraft:black_dye", "minecraft:brown_dye", "minecraft:cyan_dye", "minecraft:magenta_dye", "minecraft:light_gray_dye", "minecraft:copper_ingot", "minecraft:iron_nugget", "minecraft:gold_nugget", "minecraft:echo_shard", "minecraft:heart_of_the_sea", "minecraft:nautilus_shell", "minecraft:prismarine_shard", "minecraft:rabbit_foot", "minecraft:ender_eye", "minecraft:breeze_rod", "minecraft:amethyst_shard", "minecraft:golden_apple", "minecraft:enchanted_golden_apple", "minecraft:nether_star", "minecraft:elytra", "minecraft:dragon_breath", "minecraft:bone", "minecraft:egg", "minecraft:arrow", "minecraft:feather", "minecraft:coal", "minecraft:charcoal", "minecraft:gunpowder", "minecraft:flint_and_steel", "minecraft:iron_axe", "minecraft:stone_axe", "minecraft:wooden_sword", "minecraft:shield", "minecraft:iron_sword", "minecraft:stone_sword", "minecraft:stone_pickaxe", "minecraft:wooden_pickaxe", "minecraft:wooden_axe", "minecraft:stone_shovel", "minecraft:diamond_hoe", "minecraft:iron_shovel", "minecraft:golden_shovel", "minecraft:golden_hoe", "minecraft:golden_pickaxe"]`
  — a JSON array with exactly seventy-eight elements in that order.
- `base` = `"#minecraft:trimmable_armor"` (vanilla tag string).
- `addition` = `"#minecraft:trim_materials"` (vanilla tag string).
- `pattern` = `"example:arraytemplatededup78elem28"` — a string, parsed to
  `RecipeTrimPattern::Reference`; the viewer resolves it through
  `Host::resource(ServerData, "example:trim_pattern/arraytemplatededup78elem28.json")`,
  which carries `decal: true`.

## Expected labels, sort, strip (derived before playing)

- `slot_label` (`src/lib.rs:32-40`, template call `:215`): the template file
  value is an array, so `as_str` misses; `order.first()` (`:36-38`) returns
  `minecraft:leather_boots`. Result = base (`runtime.rs:414-422`), so
  result/preview keep the vanilla base tag.
  Derived row 7 detail verbatim (gate-verified before playing):

  `template=minecraft:leather_boots base=#minecraft:trimmable_armor material=#minecraft:trim_materials pattern=example:arraytemplatededup78elem28 result=#minecraft:trimmable_armor preview=#minecraft:trimmable_armor->#minecraft:trimmable_armor name=Arraytemplatededup78elem28 decal=true`

- Sort `(template,base,material,pattern,result)` over the 18 prepared recipes
  plus this fixture: `minecraft:host_armor_trim_smithing_template <
  minecraft:leather_boots < minecraft:raiser_armor_trim_smithing_template`,
  so the fixture is row 7, row 1 is bolt, row 19 is wild. `recipes=19` is
  verified in game before any label assertion.
- Strip at the fixture row: leather_boots itself / chainmail_boots tag
  representative / amethyst_shard tag representative / chainmail_boots tag
  representative (result = base tag), bands 0.
- `SELFTEST=1` asserts `template=minecraft:iron_ingot` and must end `EXIT:1`.
