//! `ItemLootBag`: the bag item. Its group is `LootGroup` in its `minecraft:custom_data` (Java's metadata), its
//! name `LootBag (<group>)` in the group's rarity colour, its tooltip the fortune hint. A use opens it: the group (with
//! the trash group mixed in unless Fortune III says otherwise) gives 1..MaxItems picks, dropped at the player with no
//! pickup delay, the bag's sound plays and one bag is used. A creative player sneaking opens the bag's loot list
//! instead (`GuiHandler.GUI_LOOTBAG`).

use crate::items;
use crate::model::{self, Drop, LootGroup};
use crate::state::{self, MODID};
use mod_api::text::TextStyle;
use mod_api::*;

/// The item's id, as GTNH's quests and configs name it.
pub const BAG: &str = "enhancedlootbags:lootbag";
/// The bag's group: an int component, Java's item damage (metadata).
pub const GROUP: &str = "LootGroup";
/// Where the group is kept: vanilla's custom data, which every client and server already reads and sends (a component
/// type of the mod's own isn't known to the network codec of every Sunrise build).
pub const CUSTOM_DATA: &str = "minecraft:custom_data";
pub const SOUND: &str = "enhancedlootbags:lootbag_open";

fn j(s: &str) -> JavaString {
    JavaString::from(s)
}

fn patch_of(stack: &ItemStack) -> Option<&Compound> {
    stack.components().map(|c| c.as_nbt())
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

/// `getItemDamage`: the bag's group id (0 without the component).
pub fn group_of(stack: &ItemStack) -> i32 {
    patch_of(stack)
        .and_then(|p| p.get(&j(CUSTOM_DATA)))
        .and_then(|d| match d {
            Tag::Compound(c) => c.get(&j(GROUP)).and_then(int),
            _ => None,
        })
        .unwrap_or(0)
}

/// `EnchantmentHelper.getEnchantmentLevel(fortune, stack)`.
pub fn fortune_of(stack: &ItemStack) -> i32 {
    let Some(Tag::Compound(e)) = patch_of(stack).and_then(|p| p.get(&j("minecraft:enchantments"))) else { return 0 };
    // 26.3 writes the map directly; older component forms kept it under `levels`.
    let map = match e.get(&j("levels")) {
        Some(Tag::Compound(l)) => l,
        _ => e,
    };
    map.get(&j("minecraft:fortune")).and_then(int).unwrap_or(0)
}

/// `LootGroup.createLootBagItemStack`, with `fortune` levels of Fortune when above 0.
pub fn bag_stack(host: &dyn Host, group: i32, fortune: i32) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(BAG).ok()?)?;
    let mut s = ItemStack::new(key, 1)?;
    let mut patch = Compound::new();
    if group != 0 {
        patch.insert(j(CUSTOM_DATA), Tag::compound([(GROUP, Tag::Int(group))]));
    }
    if fortune > 0 {
        patch.insert(j("minecraft:enchantments"), Tag::compound([("minecraft:fortune", Tag::Int(fortune))]));
    }
    if !patch.is_empty() {
        s.set_components(patch).ok()?;
    }
    Some(s)
}

/// Makes sure the groups are loaded (Java loads them in `PreInit`; here the first hook with the game's items does).
pub fn ensure_loaded(host: &dyn Host) {
    if state::with(|s| s.loaded).unwrap_or(false) {
        return;
    }
    let dir = host.config_dir().to_path_buf();
    state::reload(&dir, &mut |n| items::name_ok(host, n), &mut items::nbt_ok);
}

/// `text` in a chat colour (`white`, `red`, ...).
pub fn coloured(text: Text, colour: &str) -> Text {
    let mut style = TextStyle::default();
    style.color = Some(colour.to_owned());
    text.with_style(style)
}

/// `PlayerChatHelper`'s colours: info green, warning yellow, error red, plain none.
pub fn tell(host: &mut dyn ServerHost, player: u128, key_or_text: Text, colour: Option<&str>) {
    let Some(p) = host.player(player) else { return };
    let text = match colour {
        Some(c) => coloured(key_or_text, c),
        None => key_or_text,
    };
    let _ = p.tell(host, text);
}

fn lang(key: &str) -> Text {
    Text::translate(format!("{MODID}.{key}"), Vec::new())
}

/// `onItemRightClick` on the server.
pub fn use_bag(host: &mut dyn ServerHost, player: u128, hand: Hand, stack: &ItemStack) -> InteractionResult {
    ensure_loaded(&*host);
    let Some(p) = host.player(player) else { return InteractionResult::Pass };
    let creative = p.is_creative(&*host).unwrap_or(false);
    let sneaking = p.entity().is_shift_key_down(&*host).unwrap_or(false);
    if creative && sneaking {
        crate::menu::open(host, player, hand, group_of(stack));
        return InteractionResult::Consume;
    }
    let group_id = group_of(stack);
    let fortune = fortune_of(stack);
    let world = host.world_dir();
    let names = state::with(|s| s.names.clone()).unwrap_or_default();
    // Everything that reads or counts under the handler's lock; the stacks are made after.
    let exists = |d: &Drop| crate::legacy::resolve(d.item_name(), &names, &|id| items::item_exists(&*host, id)).is_some();
    let picked: Option<Vec<Vec<model::Picked>>> = state::with(|s| {
        let mut group: LootGroup = model::merged_group(&s.groups, group_id, fortune, s.options.allow_fortune_bags)?;
        model::shuffle(&mut group.drops, &mut s.rng);
        if let Some(w) = &world {
            state::counter_for(s, w);
        }
        let mut q = model::item_count(&group, &mut s.rng);
        let mut rounds = Vec::new();
        while q > 0 {
            let mut rng = std::mem::replace(&mut s.rng, model::XorShift(1));
            let round = {
                let s_ref = &mut *s;
                let mut allowed = |d: &Drop| {
                    if d.limited_drop_count <= 0 {
                        return true;
                    }
                    let key = state::loot_key(player, group.id, d.identifier());
                    let got = state::drop_count(s_ref, &key);
                    if got >= d.limited_drop_count {
                        return false;
                    }
                    state::set_drop_count(s_ref, &key, got + 1);
                    true
                };
                model::random_loot(&group, &mut rng, &mut allowed, &mut |d| {
                    let ok = exists(d);
                    if !ok {
                        state::log(&format!(
                            "Skipping loot {}; Unable to get ItemStack. Make sure this item exists!",
                            d.item_name()
                        ));
                    }
                    ok
                })
            };
            s.rng = rng;
            if round.is_empty() {
                rounds.push(round);
                break;
            }
            q -= round.len() as i32;
            rounds.push(round);
        }
        Some(rounds)
    })
    .flatten();
    let Some(rounds) = picked else {
        tell(host, player, lang("string.sorry_damaged"), Some("yellow"));
        return InteractionResult::Consume;
    };
    let Some(level) = p.level(&*host) else { return InteractionResult::Consume };
    let Some(at) = p.entity().position(&*host) else { return InteractionResult::Consume };
    for round in &rounds {
        if round.is_empty() {
            // `string.try_again`: nothing more drops and the bag stays (what dropped before stays dropped).
            tell(host, player, lang("string.try_again"), Some("yellow"));
            return InteractionResult::Consume;
        }
        for pick in round {
            let Some(stack) = items::stack(&*host, &pick.drop, pick.amount) else { continue };
            for part in items::split(&*host, stack, pick.amount.max(1) as u32) {
                if level.spawn_item(host, at[0], at[1], at[2], part, 0).is_err() {
                    state::log("Unable to spawn dropitem in world");
                }
            }
        }
    }
    let _ = level.play_sound(host, SOUND, at, SoundSource::Master, 0.75, 1.0, None);
    // One bag used (a creative player's hand keeps it, as 1.7.10's `tryUseItem` gave it back).
    let resource = ItemResource::of(stack);
    let _ = host.transaction(|host, tx| {
        ItemPlace::PlayerHand { player, hand }.extract(host, tx, &resource, 1).map(|_| ()).map_err(|_| ())
    });
    InteractionResult::Consume
}

/// `getRarity` and `getItemStackDisplayName`: `LootBag (<group>)`, coloured by the group's rarity, from the groups
/// the server sent.
pub fn name(stack: &ItemStack) -> Option<Text> {
    Some(name_of_group(group_of(stack)))
}

/// `name` for a group id (the part that runs each time a bag's name is drawn).
pub fn name_of_group(id: i32) -> Text {
    let group = state::with(|s| s.client_groups.get(id).map(|g| (g.name().to_owned(), g.rarity()))).flatten();
    let inner = if id == 0 {
        lang("string.default")
    } else {
        match &group {
            Some((name, _)) => Text::translate(name.clone(), Vec::new()),
            None => Text::literal("Error"),
        }
    };
    let rarity = group.map_or(model::Rarity::Common, |(_, r)| r);
    let text = Text::translate(format!("{MODID}.string.lootbag_templatename"), vec![inner]);
    coloured(text, rarity.color())
}

/// `addInformation`: whether the bag needs fortune, from this side's own groups.
pub fn tooltip_lines(host: &dyn ClientHost, stack: &ItemStack) -> Vec<Text> {
    let id = group_of(stack);
    let fortune = fortune_of(stack);
    let Some((combine, allow)) = state::with(|s| s.groups.get(id).map(|g| (g.combine_with_trash, s.options.allow_fortune_bags))).flatten()
    else {
        return Vec::new();
    };
    if !combine {
        return vec![lang("string.no_fortune_needed")];
    }
    if !allow {
        return Vec::new();
    }
    if fortune == 0 {
        vec![lang("string.not_fortuned")]
    } else {
        let pct = if fortune == 3 { 100 } else { 33 * fortune };
        // `String.format` of the whole line, as Java does: a translation argument would end the line's leading colour
        // code at the number, so the line is formatted here and its § codes cover all of it.
        let key = format!("{MODID}.string.fortuned");
        let line = host.translate(&key).unwrap_or_else(|| "§6Contains %s%% fewer low-tier drops.".to_owned());
        vec![Text::literal(java_format(&line, &pct.to_string()))]
    }
}

/// `String.format` of a lang line with one argument: `%s` / `%d` / `%1$s` take it, `%%` is a percent sign.
pub fn java_format(line: &str, arg: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = String::new();
        while let Some(&n) = chars.peek() {
            chars.next();
            if n.is_ascii_alphabetic() || n == '%' {
                spec.push(n);
                break;
            }
            spec.push(n);
        }
        if spec == "%" { out.push('%') } else { out.push_str(arg) }
    }
    out
}

/// `getSubItems`: a bag of each group the server sent, and its Fortune III bag where fortune bags are on and the group
/// mixes in trash.
pub fn creative_stacks(host: &dyn Host) -> Vec<ItemStack> {
    ensure_loaded(host);
    let list: Vec<(i32, bool)> = state::with(|s| {
        s.client_groups
            .groups
            .iter()
            .map(|g| (g.id, s.options.allow_fortune_bags && g.combine_with_trash))
            .collect()
    })
    .unwrap_or_default();
    let mut out = Vec::new();
    for (id, fortune) in list {
        if let Some(s) = bag_stack(host, id, 0) {
            out.push(s);
        }
        if fortune && let Some(s) = bag_stack(host, id, 3) {
            out.push(s);
        }
    }
    out
}

/// The bag's Part.
pub struct Bag;

#[mod_api::sunrise_part]
impl ItemPart for Bag {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => Some(use_bag(host, event.player, event.hand, event.stack)),
            HostSide::Client(_) => Some(InteractionResult::Consume),
        }
    }

    fn item_name(&self, _context: &dyn LoopContext, event: &mut ItemNameEvent<'_>) {
        if let Some(stack) = event.stack.project()
            && let Some(name) = name(&stack)
        {
            *event.name = Some(name);
        }
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_, '_>) {
        ensure_loaded(host);
        for line in tooltip_lines(host, event.stack) {
            let _ = event.lines.push((line, u32::MAX));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The performance budget (0.1 ms a frame): a bag's name is the only code of this mod that runs while bags are
    /// drawn (with the icon property's lookup, which is cheaper). Time it against the sample groups.
    #[test]
    fn fortune_line_formats_like_java() {
        assert_eq!(java_format("§6Contains %s%% fewer low-tier drops.", "66"), "§6Contains 66% fewer low-tier drops.");
        assert_eq!(java_format("%1$s%%", "5"), "5%");
    }

    #[test]
    fn a_bag_name_costs_microseconds() {
        let dir = std::env::temp_dir().join(format!("elb-perf-{}", std::process::id()));
        let cfg = dir.join(crate::state::FOLDER);
        std::fs::create_dir_all(&cfg).unwrap();
        assert!(crate::state::reload(&dir, &mut |_| true, &mut |_| true));
        let n = 20_000;
        let t = std::time::Instant::now();
        for i in 0..n {
            std::hint::black_box(name_of_group([0, 1, 44, 59, 99][i % 5]));
        }
        let each = t.elapsed().as_secs_f64() * 1e6 / n as f64;
        let t = std::time::Instant::now();
        for i in 0..n {
            std::hint::black_box(crate::state::with(|s| s.groups.get([1, 44][i % 2]).and_then(|g| g.icon.clone())));
        }
        let icon = t.elapsed().as_secs_f64() * 1e6 / n as f64;
        eprintln!("bag name: {each:.2} us a call; icon lookup: {icon:.2} us a call");
        // 100 bags drawn in a frame stay far under 0.1 ms only below 1 us each; allow a slow debug build 10 us.
        assert!(each < 10.0 && icon < 10.0, "name {each} us, icon {icon} us");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
