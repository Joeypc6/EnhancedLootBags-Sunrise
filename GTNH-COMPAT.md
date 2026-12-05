# GT: New Horizons compatibility

How the Java mod's ids, metadata and config map to this port, for GTNH's quest book (which names
`enhancedlootbags:lootbag` 2,183 times, mostly as rewards) and its `config/EnhancedLootBags/LootBags.xml`.

## The bag

| 1.7.10 (Java) | 26.3 (this port) |
|---|---|
| item `enhancedlootbags:lootbag` | item `enhancedlootbags:lootbag` (same id) |
| damage / metadata `N` (the loot group's `GroupMetaID`) | `minecraft:custom_data` `{LootGroup:N}` (an int); none = group 0 |
| `ench:[{id:35s,lvl:3s}]` (Fortune III bag) | `minecraft:enchantments` = `{"minecraft:fortune":3}` |
| `/give @p enhancedlootbags:lootbag 1 5` | `/give @p enhancedlootbags:lootbag[custom_data={LootGroup:5}]` |
| NEI subtype by damage | JEI subtype by the bag's custom data |
| icon `LootbagIcon="enhancedlootbags:stone_age"` (from the pack's resources) | item model select property `enhancedlootbags:icon` (case `"enhancedlootbags:stone_age"`), or `enhancedlootbags:group` (case `N`) |

A quest stack `{id:"enhancedlootbags:lootbag", Damage:N, Count:C}` is the 26.3 stack
`{id:"enhancedlootbags:lootbag", count:C, components:{"minecraft:custom_data":{LootGroup:N}}}`, without the custom data for
`N = 0`. A wildcard damage (`32767`) means "any bag": match the item and ignore components.

## The config file

`config/EnhancedLootBags/LootBags.xml` is read and written in the Java mod's own format (JAXB's), attribute for
attribute, so GTNH's file (52 groups, 2,119 drops) loads as it is. A file written by `/lootbags addloot` loads in Java
too, as long as its items exist there.

| Attribute | Meaning, as in Java |
|---|---|
| `LootGroup GroupMetaID` | the bag's group (its metadata in Java, its custom data here) |
| `GroupName` | a lang key or text; GTNH's are `dreamcraft.lootbag.group.*`, translated by GTNH's lang files (shown as the key without them, as in Java without dreamcraft) |
| `Rarity` | 0..3 common, uncommon, rare, epic; anything else (GTNH uses 4) is common |
| `MinItems`, `MaxItems` | MinItems, or 1..MaxItems when MaxItems is larger (Java's `nextInt(max) + 1`) |
| `CombineTrashGroup`, `TrashGroup` | the group whose drops are mixed in, their weights cut by fortune |
| `LootbagIcon` | the icon (see above) |
| `Loot Identifier` | unique id, keys the per-player limit (`uuid_group_id`, saved in `<world>/enhancedlootbags/LootBags.dat`) |
| `ItemName` | `modid:name[:meta]` (1.7.10) or a 26.3 id |
| `Amount`, `RandomAmount` | the count, or 1..Amount |
| `NBTTag` | the stack's 1.7.10 NBT, or a 26.3 component patch (namespaced keys) |
| `Chance` | the weight |
| `ItemGroup` | drops sharing it always drop together |
| `LimitedDropCount` | how often one player can get it (0: unlimited) |

### Item names

1.7.10 names are translated to 26.3:

- vanilla: the Flattening's renames and meta splits (`minecraft:coal:1` → `minecraft:charcoal`, `minecraft:fish:2` →
  `minecraft:tropical_fish`, `minecraft:dye:15` → `minecraft:bone_meal`, `minecraft:skull:4` → `minecraft:creeper_head`,
  `minecraft:cooked_fished:1` → `minecraft:cooked_salmon`, `minecraft:reeds` → `minecraft:sugar_cane`, logs, planks,
  saplings, wool, glass, flowers, records, ...), potions by damage value (`minecraft:potion:8270` →
  `minecraft:potion` with `long_invisibility`; 16384 is a splash potion), spawn eggs by 1.7.10 entity id
  (`minecraft:spawn_egg:96` → `minecraft:mooshroom_spawn_egg`);
- other mods: `config/EnhancedLootBags/ItemNames.txt`, one `Old:name[:meta] = new:id` per line (the name with its
  meta first, then without), else the name lowercased if the game has it.

GTNH's file names 195 vanilla drops; the rest are GregTech, Forestry, Pam's, Witchery, Thaumcraft, Railcraft,
Galacticraft and other mods. Without those mods' items the Java mod refuses the file (`VerifyConfig`) and so does this
port; set `B:SkipUnknownItems=true` in `config/EnhancedLootBags/enhancedlootbags.cfg` to load it with those drops left
out, or map them in `ItemNames.txt` to the Sunrise ports' items.

### Tags

`display.Name` → `minecraft:custom_name`, `display.Lore` → `minecraft:lore`, `display.color` →
`minecraft:dyed_color`, `ench` → `minecraft:enchantments`, `StoredEnchantments` → `minecraft:stored_enchantments`
(1.7.10's numeric ids), `RepairCost` → `minecraft:repair_cost`, `Unbreakable` → `minecraft:unbreakable`; everything
else (and unknown enchantment ids) goes to `minecraft:custom_data` unchanged, where a port of that mod can read it.
