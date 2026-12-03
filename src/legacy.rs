//! 1.7.10 item names and tags in 26.3 terms. GTNH's loot file names items as `ItemDescriptor` writes them
//! (`modid:name` or `modid:name:meta`) with 1.7.10 NBT; 26.3 has flattened ids and data components. This module turns
//! a drop's `ItemName` and `NBTTag` into a 26.3 id and a component patch:
//!
//! - a name that is already a 26.3 id (and has no meta) is kept;
//! - vanilla 1.7.10 names go through the Flattening's renames and meta splits (dyes, wool, logs, fish, skulls,
//!   potions by damage value, spawn eggs by entity id, ...);
//! - a pack can map any other name in `config/EnhancedLootBags/ItemNames.txt` (`Old:name:meta = new:id`);
//! - other names are tried lowercased (`IronChest:BlockIronChest` -> `ironchest:blockironchest`), else unknown;
//! - a legacy tag's `display.Name`, `display.Lore`, `display.color`, `ench`, `StoredEnchantments`, `RepairCost` and
//!   `Unbreakable` become components, the rest `minecraft:custom_data`; a tag whose keys are namespaced
//!   (`{"minecraft:custom_name":...}`) is already a 26.3 component patch and is used as it is.

use crate::snbt;
use mod_api::{Compound, JavaString, Tag};
use std::collections::HashMap;

/// `ItemDescriptor.fromString`'s parts: the name without its meta, and the meta (0 when absent).
pub fn split_name(name: &str) -> (String, i32) {
    let name = name.trim();
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() >= 3
        && let Ok(meta) = parts[parts.len() - 1].parse::<i32>()
    {
        return (parts[..parts.len() - 1].join(":"), meta);
    }
    if parts.len() == 1 {
        return (format!("minecraft:{name}"), 0);
    }
    (name.to_owned(), 0)
}

/// A drop's item as 26.3 has it.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub id: String,
    pub components: Compound,
}

fn j(s: &str) -> JavaString {
    JavaString::from(s)
}

fn string(t: &Tag) -> Option<String> {
    match t {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

fn int(t: &Tag) -> Option<i32> {
    match t {
        Tag::Byte(b) => Some(i32::from(*b)),
        Tag::Short(s) => Some(i32::from(*s)),
        Tag::Int(i) => Some(*i),
        Tag::Long(l) => Some(*l as i32),
        _ => None,
    }
}

const COLOURS: [&str; 16] = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple",
    "blue", "brown", "green", "red", "black",
];
/// `minecraft:dye` metas (0 ink sac .. 15 bone meal).
const DYES: [&str; 16] = [
    "ink_sac", "red_dye", "green_dye", "cocoa_beans", "lapis_lazuli", "purple_dye", "cyan_dye", "light_gray_dye",
    "gray_dye", "pink_dye", "lime_dye", "yellow_dye", "light_blue_dye", "magenta_dye", "orange_dye", "bone_meal",
];
const WOODS: [&str; 6] = ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak"];

/// The 1.7.10 vanilla name and meta's 26.3 id, without components (potions, eggs and the like are `special`).
fn vanilla_id(name: &str, meta: i32) -> Option<String> {
    let m = meta.max(0) as usize;
    let pick = |list: &[&str]| list.get(m).map(|s| (*s).to_owned());
    let coloured = |suffix: &str| COLOURS.get(m).map(|c| format!("{c}_{suffix}"));
    let id = match name {
        "dye" => pick(&DYES)?,
        "wool" => coloured("wool")?,
        "carpet" => coloured("carpet")?,
        "stained_glass" => coloured("stained_glass")?,
        "stained_glass_pane" => coloured("stained_glass_pane")?,
        "stained_hardened_clay" => coloured("terracotta")?,
        "hardened_clay" => "terracotta".into(),
        "planks" => format!("{}_planks", WOODS.get(m)?),
        "sapling" => format!("{}_sapling", WOODS.get(m)?),
        "log" => format!("{}_log", WOODS.get(m & 3)?),
        "log2" => format!("{}_log", WOODS.get(4 + (m & 1))?),
        "leaves" => format!("{}_leaves", WOODS.get(m & 3)?),
        "leaves2" => format!("{}_leaves", WOODS.get(4 + (m & 1))?),
        "wooden_slab" => format!("{}_slab", WOODS.get(m & 7)?),
        "coal" => pick(&["coal", "charcoal"])?,
        "fish" => pick(&["cod", "salmon", "tropical_fish", "pufferfish"])?,
        "cooked_fished" => pick(&["cooked_cod", "cooked_salmon"])?,
        "golden_apple" => pick(&["golden_apple", "enchanted_golden_apple"])?,
        "skull" => pick(&["skeleton_skull", "wither_skeleton_skull", "zombie_head", "player_head", "creeper_head"])?,
        "red_flower" => pick(&[
            "poppy", "blue_orchid", "allium", "azure_bluet", "red_tulip", "orange_tulip", "white_tulip", "pink_tulip",
            "oxeye_daisy",
        ])?,
        "double_plant" => pick(&["sunflower", "lilac", "tall_grass", "large_fern", "rose_bush", "peony"])?,
        "tallgrass" => pick(&["dead_bush", "short_grass", "fern"])?,
        "stonebrick" => pick(&["stone_bricks", "mossy_stone_bricks", "cracked_stone_bricks", "chiseled_stone_bricks"])?,
        "sandstone" => pick(&["sandstone", "chiseled_sandstone", "cut_sandstone"])?,
        "quartz_block" => pick(&["quartz_block", "chiseled_quartz_block", "quartz_pillar"])?,
        "stone_slab" => pick(&[
            "smooth_stone_slab", "sandstone_slab", "oak_slab", "cobblestone_slab", "brick_slab", "stone_brick_slab",
            "nether_brick_slab", "quartz_slab",
        ])?,
        "monster_egg" => pick(&[
            "infested_stone", "infested_cobblestone", "infested_stone_bricks", "infested_mossy_stone_bricks",
            "infested_cracked_stone_bricks", "infested_chiseled_stone_bricks",
        ])?,
        "cobblestone_wall" => pick(&["cobblestone_wall", "mossy_cobblestone_wall"])?,
        "anvil" => pick(&["anvil", "chipped_anvil", "damaged_anvil"])?,
        "sponge" => pick(&["sponge", "wet_sponge"])?,
        "sand" => pick(&["sand", "red_sand"])?,
        "dirt" => pick(&["dirt", "coarse_dirt", "podzol"])?,
        "prismarine" => pick(&["prismarine", "prismarine_bricks", "dark_prismarine"])?,
        _ if meta != 0 => return None,
        "reeds" => "sugar_cane".into(),
        "speckled_melon" => "glistering_melon_slice".into(),
        "melon" => "melon_slice".into(),
        "melon_block" => "melon".into(),
        "fireworks" => "firework_rocket".into(),
        "firework_charge" => "firework_star".into(),
        "netherbrick" => "nether_brick".into(),
        "nether_brick" => "nether_bricks".into(),
        "fence" => "oak_fence".into(),
        "fence_gate" => "oak_fence_gate".into(),
        "wooden_door" => "oak_door".into(),
        "trapdoor" => "oak_trapdoor".into(),
        "wooden_pressure_plate" => "oak_pressure_plate".into(),
        "wooden_button" => "oak_button".into(),
        "sign" => "oak_sign".into(),
        "boat" => "oak_boat".into(),
        "yellow_flower" => "dandelion".into(),
        "deadbush" => "dead_bush".into(),
        "waterlily" => "lily_pad".into(),
        "web" => "cobweb".into(),
        "snow" => "snow_block".into(),
        "snow_layer" => "snow".into(),
        "lit_pumpkin" => "jack_o_lantern".into(),
        "pumpkin" => "carved_pumpkin".into(),
        "noteblock" => "note_block".into(),
        "golden_rail" => "powered_rail".into(),
        "mob_spawner" => "spawner".into(),
        "brick_block" => "bricks".into(),
        "grass" => "grass_block".into(),
        "stone_stairs" => "cobblestone_stairs".into(),
        "red_mushroom_block" | "brown_mushroom_block" => name.into(),
        "monster_egg_stone" => "infested_stone".into(),
        "quartz_ore" => "nether_quartz_ore".into(),
        "mycelium" => "mycelium".into(),
        "piston_extension" | "piston_head" => return None,
        "chest_minecart" | "furnace_minecart" | "hopper_minecart" | "tnt_minecart" | "command_block_minecart" => {
            name.into()
        }
        "record_11" => "music_disc_11".into(),
        "record_13" => "music_disc_13".into(),
        "record_blocks" => "music_disc_blocks".into(),
        "record_cat" => "music_disc_cat".into(),
        "record_chirp" => "music_disc_chirp".into(),
        "record_far" => "music_disc_far".into(),
        "record_mall" => "music_disc_mall".into(),
        "record_mellohi" => "music_disc_mellohi".into(),
        "record_stal" => "music_disc_stal".into(),
        "record_strad" => "music_disc_strad".into(),
        "record_wait" => "music_disc_wait".into(),
        "record_ward" => "music_disc_ward".into(),
        "carrot_on_a_stick" => "carrot_on_a_stick".into(),
        "cooked_fish" => "cooked_cod".into(),
        "potato" | "poisonous_potato" | "baked_potato" | "carrot" | "golden_carrot" => name.into(),
        "iron_horse_armor" | "golden_horse_armor" | "diamond_horse_armor" => name.into(),
        _ => name.into(),
    };
    Some(format!("minecraft:{id}"))
}

/// 1.7.10's `EntityList` ids of the mobs with a spawn egg.
fn egg_entity(id: i32) -> Option<&'static str> {
    Some(match id {
        50 => "creeper",
        51 => "skeleton",
        52 => "spider",
        54 => "zombie",
        55 => "slime",
        56 => "ghast",
        57 => "zombified_piglin",
        58 => "enderman",
        59 => "cave_spider",
        60 => "silverfish",
        61 => "blaze",
        62 => "magma_cube",
        65 => "bat",
        66 => "witch",
        90 => "pig",
        91 => "sheep",
        92 => "cow",
        93 => "chicken",
        94 => "squid",
        95 => "wolf",
        96 => "mooshroom",
        98 => "ocelot",
        100 => "horse",
        120 => "villager",
        _ => return None,
    })
}

/// A potion's 1.7.10 damage value: its item (splash or not) and potion id.
fn potion(meta: i32) -> (String, Option<String>) {
    let item = if meta & 16384 != 0 { "minecraft:splash_potion" } else { "minecraft:potion" };
    let base = match meta & 15 {
        1 => Some("regeneration"),
        2 => Some("swiftness"),
        3 => Some("fire_resistance"),
        4 => Some("poison"),
        5 => Some("healing"),
        6 => Some("night_vision"),
        8 => Some("weakness"),
        9 => Some("strength"),
        10 => Some("slowness"),
        12 => Some("harming"),
        13 => Some("water_breathing"),
        14 => Some("invisibility"),
        _ => None,
    };
    let Some(base) = base else {
        let plain = match meta & 63 {
            0 => "water",
            16 => "awkward",
            32 => "thick",
            _ => "mundane",
        };
        return (item.into(), Some(format!("minecraft:{plain}")));
    };
    // 26.3's variants: which have a strong or long form.
    let strong = ["regeneration", "swiftness", "poison", "healing", "strength", "harming", "slowness"];
    let long = [
        "regeneration", "swiftness", "fire_resistance", "poison", "night_vision", "weakness", "strength", "slowness",
        "water_breathing", "invisibility",
    ];
    let name = if meta & 32 != 0 && strong.contains(&base) {
        format!("strong_{base}")
    } else if meta & 64 != 0 && long.contains(&base) {
        format!("long_{base}")
    } else {
        base.to_owned()
    };
    (item.into(), Some(format!("minecraft:{name}")))
}

/// 1.7.10's numeric enchantment ids.
pub fn enchantment(id: i32) -> Option<&'static str> {
    Some(match id {
        0 => "protection",
        1 => "fire_protection",
        2 => "feather_falling",
        3 => "blast_protection",
        4 => "projectile_protection",
        5 => "respiration",
        6 => "aqua_affinity",
        7 => "thorns",
        16 => "sharpness",
        17 => "smite",
        18 => "bane_of_arthropods",
        19 => "knockback",
        20 => "fire_aspect",
        21 => "looting",
        32 => "efficiency",
        33 => "silk_touch",
        34 => "unbreaking",
        35 => "fortune",
        48 => "power",
        49 => "punch",
        50 => "flame",
        51 => "infinity",
        61 => "luck_of_the_sea",
        62 => "lure",
        _ => return None,
    })
}

/// The pack's own name map (`ItemNames.txt`): `Old:name[:meta] = new:id`, `#` comments.
pub fn parse_name_map(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|l| {
            let l = l.split('#').next()?.trim();
            let (k, v) = l.split_once('=')?;
            let (k, v) = (k.trim(), v.trim());
            (!k.is_empty() && !v.is_empty()).then(|| (k.to_owned(), v.to_owned()))
        })
        .collect()
}

/// The 26.3 item for a drop's `ItemName`: candidates in order, the first the game has wins (`exists`).
pub fn resolve(name: &str, map: &HashMap<String, String>, exists: &dyn Fn(&str) -> bool) -> Option<Resolved> {
    let none = || Compound::new();
    let raw = name.trim();
    let (base, meta) = split_name(raw);
    // The pack's map first: with the meta, then without.
    for key in [format!("{base}:{meta}"), raw.to_owned(), base.clone()] {
        if let Some(to) = map.get(&key)
            && exists(to)
        {
            return Some(Resolved { id: to.clone(), components: none() });
        }
    }
    let (ns, path) = base.split_once(':').unwrap_or(("minecraft", base.as_str()));
    if ns == "minecraft" {
        match path {
            "potion" if meta != 0 => {
                let (item, contents) = potion(meta);
                let mut c = none();
                if let Some(p) = contents {
                    c.insert(j("minecraft:potion_contents"), Tag::compound([("potion", Tag::String(j(&p)))]));
                }
                return exists(&item).then_some(Resolved { id: item, components: c });
            }
            "spawn_egg" => {
                let id = format!("minecraft:{}_spawn_egg", egg_entity(meta)?);
                return exists(&id).then_some(Resolved { id, components: none() });
            }
            _ => {}
        }
        // Names 26.3 kept for something else: 1.7.10's melon is a slice, snow a block, nether_brick the block,
        // pumpkin the carved one, stone_slab the smooth stone slab.
        const MOVED: [&str; 6] = ["pumpkin", "melon", "snow", "fence", "nether_brick", "stone_slab"];
        if meta == 0 && exists(&base) && !MOVED.contains(&path) {
            return Some(Resolved { id: base, components: none() });
        }
        let id = vanilla_id(path, meta)?;
        return exists(&id).then_some(Resolved { id, components: none() });
    }
    if meta == 0 {
        if exists(&base) {
            return Some(Resolved { id: base, components: none() });
        }
        let lower = base.to_ascii_lowercase();
        if exists(&lower) {
            return Some(Resolved { id: lower, components: none() });
        }
    }
    None
}

/// Whether a tag is a 26.3 component patch (namespaced keys) rather than a 1.7.10 item tag.
pub fn is_component_patch(tag: &Compound) -> bool {
    !tag.is_empty() && tag.keys().all(|k| k.to_string_lossy().trim_start_matches('!').contains(':'))
}

fn enchant_map(list: &Tag) -> (Compound, Vec<Tag>) {
    let mut out = Compound::new();
    let mut unknown = Vec::new();
    if let Tag::List(items) = list {
        for e in items {
            let id = e.get("id").and_then(int);
            let lvl = e.get("lvl").and_then(int).unwrap_or(1);
            match id.and_then(enchantment) {
                Some(name) => {
                    out.insert(j(&format!("minecraft:{name}")), Tag::Int(lvl));
                }
                None => unknown.push(e.clone()),
            }
        }
    }
    (out, unknown)
}

/// A drop's `NBTTag` as a component patch, merged over `base` (the item's own components from `resolve`).
pub fn components(nbt: &str, base: &Compound) -> Result<Compound, String> {
    let mut out = base.clone();
    let nbt = nbt.trim();
    if nbt.is_empty() {
        return Ok(out);
    }
    let tag = snbt::parse_compound(nbt)?;
    if is_component_patch(&tag) {
        for (k, v) in tag.iter() {
            out.insert(k.clone(), v.clone());
        }
        return Ok(out);
    }
    let mut rest = tag.clone();
    if let Some(Tag::Compound(mut display)) = rest.remove(&j("display")) {
        if let Some(name) = display.remove(&j("Name")).as_ref().and_then(string) {
            out.insert(j("minecraft:custom_name"), Tag::String(j(&name)));
        }
        if let Some(Tag::List(lore)) = display.remove(&j("Lore")) {
            out.insert(j("minecraft:lore"), Tag::List(lore.into_iter().filter(|t| matches!(t, Tag::String(_))).collect()));
        }
        if let Some(colour) = display.remove(&j("color")).as_ref().and_then(int) {
            out.insert(j("minecraft:dyed_color"), Tag::Int(colour));
        }
        if !display.is_empty() {
            rest.insert(j("display"), Tag::Compound(display));
        }
    }
    for (key, component) in [("ench", "minecraft:enchantments"), ("StoredEnchantments", "minecraft:stored_enchantments")] {
        if let Some(list) = rest.remove(&j(key)) {
            let (map, unknown) = enchant_map(&list);
            if !map.is_empty() {
                out.insert(j(component), Tag::Compound(map));
            }
            if !unknown.is_empty() {
                rest.insert(j(key), Tag::List(unknown));
            }
        }
    }
    if let Some(cost) = rest.remove(&j("RepairCost")).as_ref().and_then(int) {
        out.insert(j("minecraft:repair_cost"), Tag::Int(cost));
    }
    if let Some(u) = rest.remove(&j("Unbreakable")).as_ref().and_then(int)
        && u != 0
    {
        out.insert(j("minecraft:unbreakable"), Tag::Compound(Compound::new()));
    }
    if !rest.is_empty() {
        out.insert(j("minecraft:custom_data"), Tag::Compound(rest));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vanilla(id: &str) -> bool {
        // Enough of 26.3's ids for the tests: anything but the 1.7.10-only names.
        !["minecraft:reeds", "minecraft:fish", "minecraft:coal_1", "minecraft:fence", "minecraft:cooked_fished",
          "minecraft:skull", "minecraft:dye", "minecraft:sapling", "minecraft:log", "minecraft:spawn_egg",
          "minecraft:boat", "minecraft:wooden_pressure_plate", "minecraft:fence_gate", "minecraft:brick_block",
          "minecraft:speckled_melon"]
            .contains(&id)
            && id.starts_with("minecraft:")
    }

    fn id(name: &str) -> Option<String> {
        resolve(name, &HashMap::new(), &vanilla).map(|r| r.id)
    }

    #[test]
    fn names() {
        assert_eq!(split_name("minecraft:coal:1"), ("minecraft:coal".into(), 1));
        assert_eq!(split_name("Natura:Rare Sapling:1"), ("Natura:Rare Sapling".into(), 1));
        assert_eq!(split_name("minecraft:diamond"), ("minecraft:diamond".into(), 0));
        assert_eq!(id("minecraft:coal:1").as_deref(), Some("minecraft:charcoal"));
        assert_eq!(id("minecraft:coal").as_deref(), Some("minecraft:coal"));
        assert_eq!(id("minecraft:fish:2").as_deref(), Some("minecraft:tropical_fish"));
        assert_eq!(id("minecraft:fish").as_deref(), Some("minecraft:cod"));
        assert_eq!(id("minecraft:cooked_fished:1").as_deref(), Some("minecraft:cooked_salmon"));
        assert_eq!(id("minecraft:dye:15").as_deref(), Some("minecraft:bone_meal"));
        assert_eq!(id("minecraft:skull:4").as_deref(), Some("minecraft:creeper_head"));
        assert_eq!(id("minecraft:sapling:5").as_deref(), Some("minecraft:dark_oak_sapling"));
        assert_eq!(id("minecraft:spawn_egg:96").as_deref(), Some("minecraft:mooshroom_spawn_egg"));
        assert_eq!(id("minecraft:reeds").as_deref(), Some("minecraft:sugar_cane"));
        assert_eq!(id("minecraft:melon").as_deref(), Some("minecraft:melon_slice"));
        assert_eq!(id("minecraft:fence").as_deref(), Some("minecraft:oak_fence"));
        assert_eq!(id("minecraft:boat").as_deref(), Some("minecraft:oak_boat"));
        assert_eq!(id("minecraft:golden_apple:1").as_deref(), Some("minecraft:enchanted_golden_apple"));
        assert_eq!(id("minecraft:charcoal").as_deref(), Some("minecraft:charcoal"));
        assert_eq!(id("Forestry:apiaristHelmet"), None);
        let map = parse_name_map("# pack map\nForestry:apiaristHelmet = minecraft:leather_helmet\nNatura:Rare Sapling:1=minecraft:oak_sapling\n");
        assert_eq!(resolve("Forestry:apiaristHelmet", &map, &vanilla).unwrap().id, "minecraft:leather_helmet");
        assert_eq!(resolve("Natura:Rare Sapling:1", &map, &vanilla).unwrap().id, "minecraft:oak_sapling");
    }

    #[test]
    fn potions() {
        let r = resolve("minecraft:potion:8270", &HashMap::new(), &vanilla).unwrap();
        assert_eq!(r.id, "minecraft:potion");
        let p = r.components.get(&j("minecraft:potion_contents")).unwrap().get("potion").unwrap().clone();
        assert_eq!(p, Tag::String(j("minecraft:long_invisibility")));
        let s = resolve("minecraft:potion:16421", &HashMap::new(), &vanilla).unwrap();
        assert_eq!(s.id, "minecraft:splash_potion");
        let p = s.components.get(&j("minecraft:potion_contents")).unwrap().get("potion").unwrap().clone();
        assert_eq!(p, Tag::String(j("minecraft:strong_healing")));
    }

    #[test]
    fn tags_to_components() {
        let c = components("{display:{Name:\"Nemo\",Lore:[0:\"Looks like you found him\"]}}", &Compound::new()).unwrap();
        assert_eq!(c.get(&j("minecraft:custom_name")), Some(&Tag::String(j("Nemo"))));
        assert!(matches!(c.get(&j("minecraft:lore")), Some(Tag::List(l)) if l.len() == 1));
        assert!(c.get(&j("minecraft:custom_data")).is_none());
        let e = components("{StoredEnchantments:[0:{lvl:2s,id:35s},1:{lvl:1s,id:78s}],Energy:5}", &Compound::new()).unwrap();
        let stored = e.get(&j("minecraft:stored_enchantments")).unwrap();
        assert_eq!(stored.get("minecraft:fortune"), Some(&Tag::Int(2)));
        let data = e.get(&j("minecraft:custom_data")).unwrap();
        assert_eq!(data.get("Energy"), Some(&Tag::Int(5)));
        assert!(matches!(data.get("StoredEnchantments"), Some(Tag::List(l)) if l.len() == 1));
        let modern = components("{\"minecraft:custom_name\":\"X\"}", &Compound::new()).unwrap();
        assert_eq!(modern.get(&j("minecraft:custom_name")), Some(&Tag::String(j("X"))));
        assert!(components("{broken", &Compound::new()).is_err());
    }
}
