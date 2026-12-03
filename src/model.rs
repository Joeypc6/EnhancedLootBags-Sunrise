//! The loot groups and the rules that pick from them: `LootGroups`, `LootGroup`, `Drop` (the serializer classes),
//! `LootGroupsFactory`, and the pure parts of `LootGroupsHandler` and `ItemLootBag` (merging the trash group, fortune,
//! weighted picks, drop groups, percentages, the config checks). Nothing here touches the game: the item lookup and the
//! per-player drop counter come in as closures, so every rule is unit tested.

/// `LootGroups`: the whole file.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct LootGroups {
    pub groups: Vec<LootGroup>,
}

/// `LootGroups.LootGroup`. Field names follow the XML attributes.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct LootGroup {
    /// `GroupMetaID`: the bag's id (Java's item metadata).
    pub id: i32,
    /// `GroupName`: shown in the bag's name; a lang key or plain text.
    pub name: Option<String>,
    /// `Rarity`: `EnumRarity` ordinal 0..3 (common, uncommon, rare, epic); anything else is common.
    pub rarity: i32,
    pub min_items: i32,
    pub max_items: i32,
    /// `CombineTrashGroup`.
    pub combine_with_trash: bool,
    /// `TrashGroup`: the group whose drops are mixed in.
    pub trash_group: i32,
    /// `LootbagIcon`: the bag's icon for this group, a `namespace:name` texture.
    pub icon: Option<String>,
    pub drops: Vec<Drop>,
}

/// `LootGroups.LootGroup.Drop`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Drop {
    /// `Identifier`: unique; keys the per-player drop limit.
    pub identifier: Option<String>,
    /// `ItemName`: `modid:name` or `modid:name:meta` (1.7.10), or a 26.3 id.
    pub item_name: Option<String>,
    pub amount: i32,
    /// `NBTTag`: the stack's tag (1.7.10 SNBT) or a 26.3 component patch.
    pub nbt: Option<String>,
    /// `Chance`: the weight.
    pub chance: i32,
    /// `ItemGroup`: drops of one item group always drop together.
    pub item_group: Option<String>,
    /// `LimitedDropCount`: 0 is unlimited, else how often one player may get it.
    pub limited_drop_count: i32,
    /// `RandomAmount`: 1..amount instead of amount.
    pub random_amount: bool,
}

impl Drop {
    /// `getItemDropGroup`: null reads as empty.
    pub fn item_group(&self) -> &str {
        self.item_group.as_deref().unwrap_or("")
    }

    pub fn identifier(&self) -> &str {
        self.identifier.as_deref().unwrap_or("")
    }

    pub fn item_name(&self) -> &str {
        self.item_name.as_deref().unwrap_or("")
    }

    pub fn nbt(&self) -> &str {
        self.nbt.as_deref().unwrap_or("")
    }
}

/// `EnumRarity` (1.7.10): the name's colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl Rarity {
    /// The 26.3 chat colour name of `EnumRarity.rarityColor`.
    pub fn color(self) -> &'static str {
        match self {
            Rarity::Common => "white",
            Rarity::Uncommon => "yellow",
            Rarity::Rare => "aqua",
            Rarity::Epic => "light_purple",
        }
    }
}

impl LootGroup {
    /// `getMaxWeight`: the drops' weights summed.
    pub fn max_weight(&self) -> i32 {
        self.drops.iter().map(|d| d.chance).sum()
    }

    /// `getGroupRarity`.
    pub fn rarity(&self) -> Rarity {
        match self.rarity {
            1 => Rarity::Uncommon,
            2 => Rarity::Rare,
            3 => Rarity::Epic,
            _ => Rarity::Common,
        }
    }

    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }

    /// `LootGroupsFactory.createLootGroup`.
    pub fn new(id: i32, name: &str, rarity: i32, min_items: i32, max_items: i32, combine: bool) -> Self {
        LootGroup {
            id,
            name: Some(name.to_owned()),
            rarity,
            min_items,
            max_items,
            combine_with_trash: combine,
            ..LootGroup::default()
        }
    }

    /// `LootGroupsFactory.copyLootGroup`: id, rarity, name, min, max and the trash flag, with or without the drops.
    /// (The trash group's id and the icon aren't copied, as in Java: the client's copy of the groups has neither.)
    pub fn copy(&self, include_drops: bool) -> Self {
        LootGroup {
            id: self.id,
            name: self.name.clone(),
            rarity: self.rarity,
            min_items: self.min_items,
            max_items: self.max_items,
            combine_with_trash: self.combine_with_trash,
            trash_group: 0,
            icon: None,
            drops: if include_drops { self.drops.clone() } else { Vec::new() },
        }
    }
}

impl LootGroups {
    /// `getGroupByID`.
    pub fn get(&self, id: i32) -> Option<&LootGroup> {
        self.groups.iter().find(|g| g.id == id)
    }

    pub fn get_mut(&mut self, id: i32) -> Option<&mut LootGroup> {
        self.groups.iter_mut().find(|g| g.id == id)
    }

    /// `LootGroupsFactory.copy(groups, false)`: what the server sends its clients (no drops, no trash ids, no icons).
    pub fn reduced(&self) -> LootGroups {
        LootGroups { groups: self.groups.iter().map(|g| g.copy(false)).collect() }
    }
}

/// `LootGroupsHandler.InitSampleConfig`: the file written when there is none.
pub fn sample_config() -> LootGroups {
    let diamond = Drop {
        identifier: Some("sample_Loot_DiamondDrop".into()),
        item_name: Some("minecraft:diamond".into()),
        amount: 1,
        nbt: Some("{display:{Lore:[\"Oh, shiny\"]}}".into()),
        chance: 100,
        item_group: Some(String::new()),
        limited_drop_count: 5,
        random_amount: false,
    };
    let cake = Drop {
        identifier: Some("sample_Loot_CakeDrop".into()),
        item_name: Some("minecraft:cake".into()),
        amount: 1,
        nbt: Some(String::new()),
        chance: 100,
        item_group: Some(String::new()),
        limited_drop_count: 0,
        random_amount: false,
    };
    let charcoal = Drop {
        identifier: Some("sample_Loot_CharcoalDrop".into()),
        item_name: Some("minecraft:coal:1".into()),
        amount: 5,
        nbt: Some(String::new()),
        chance: 100,
        item_group: Some(String::new()),
        limited_drop_count: 0,
        random_amount: true,
    };
    let mut trash = LootGroup::new(0, "Generic trash group", 0, 1, 1, false);
    let mut sample = LootGroup::new(1, "Sample Item group", 0, 1, 1, true);
    sample.drops.push(diamond);
    sample.drops.push(cake);
    trash.drops.push(charcoal);
    LootGroups { groups: vec![sample, trash] }
}

/// `recalcWeightByFortune`: each Fortune level takes a third off the trash weights; Fortune III takes them all.
pub fn recalc_weight_by_fortune(old: i32, fortune: i32) -> i32 {
    if fortune > 0 {
        if fortune < 3 {
            return old - (f64::from(old) * (0.33 * f64::from(fortune))).floor() as i32;
        }
        return 0;
    }
    old
}

/// `getMergedGroupFromID`: the group a bag opens. A group that doesn't combine with trash, or a Fortune III bag when
/// fortune bags are on, opens as it is; otherwise the trash group's drops are added, their weights cut by fortune.
pub fn merged_group(groups: &LootGroups, id: i32, fortune: i32, allow_fortune_bags: bool) -> Option<LootGroup> {
    let target = groups.get(id)?;
    if !target.combine_with_trash || (allow_fortune_bags && fortune == 3) {
        return Some(target.clone());
    }
    let Some(trash) = groups.get(target.trash_group) else { return Some(target.clone()) };
    let mut merged = target.copy(true);
    for d in &trash.drops {
        let mut c = d.clone();
        c.chance = recalc_weight_by_fortune(d.chance, fortune);
        merged.drops.push(c);
    }
    Some(merged)
}

/// `getItemGroupDrops`: the drop alone, or every drop of its item group.
pub fn item_group_drops<'a>(group: &'a LootGroup, selected: &'a Drop) -> Vec<&'a Drop> {
    if selected.item_group().is_empty() {
        return vec![selected];
    }
    let mut out: Vec<&Drop> =
        group.drops.iter().filter(|d| d.item_group().eq_ignore_ascii_case(selected.item_group())).collect();
    if out.is_empty() {
        out.push(selected);
    }
    out
}

/// The random numbers the rules need (`java.util.Random`'s `nextDouble` and `nextInt`).
pub trait Rng {
    fn next_double(&mut self) -> f64;
    /// 0..bound; `bound` > 0.
    fn next_int(&mut self, bound: i32) -> i32;
}

/// A xorshift64* generator, seeded from the clock as `new Random(System.currentTimeMillis())` is.
pub struct XorShift(pub u64);

impl XorShift {
    pub fn from_clock() -> Self {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        XorShift(t | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

impl Rng for XorShift {
    fn next_double(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn next_int(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            return 0;
        }
        (self.next() % bound as u64) as i32
    }
}

/// `shuffleLoot`: `Collections.shuffle` a random 0..9 times.
pub fn shuffle(drops: &mut [Drop], rng: &mut dyn Rng) {
    let times = rng.next_int(10);
    for _ in 0..times {
        for i in (1..drops.len()).rev() {
            let j = rng.next_int(i as i32 + 1) as usize;
            drops.swap(i, j);
        }
    }
}

/// One stack a pick gives: the drop it came from and how many (already split to the item's stack size by the
/// caller).
#[derive(Debug, Clone, PartialEq)]
pub struct Picked {
    pub drop: Drop,
    pub amount: i32,
}

/// `getRandomLootItems`: up to 10 tries at a weighted pick; each pick gives its whole item group, less the drops the
/// player has had their limit of (`allowed` checks and counts one up, as `isDropAllowedForPlayer(.., true)`). `exists`
/// says whether a drop's item can be made (a drop whose item can't is skipped and logged by the caller). As in Java,
/// the pending drops of a failed try are kept for the next.
pub fn random_loot(
    group: &LootGroup,
    rng: &mut dyn Rng,
    allowed: &mut dyn FnMut(&Drop) -> bool,
    exists: &mut dyn FnMut(&Drop) -> bool,
) -> Vec<Picked> {
    let mut out = Vec::new();
    let mut pending: Vec<Drop> = Vec::new();
    let mut selected: Option<usize> = None;
    let mut runs = 0;
    let max_weight = group.max_weight();
    loop {
        let mut rnd = rng.next_double() * f64::from(max_weight);
        for (i, d) in group.drops.iter().enumerate() {
            rnd -= f64::from(d.chance);
            if rnd <= 0.0 {
                selected = Some(i);
                break;
            }
        }
        if let Some(i) = selected {
            for d in item_group_drops(group, &group.drops[i]) {
                if allowed(d) {
                    pending.push(d.clone());
                }
            }
            for d in &pending {
                let mut amount = d.amount;
                if d.random_amount && amount > 0 {
                    amount = rng.next_int(amount) + 1;
                }
                if amount <= 0 || !exists(d) {
                    continue;
                }
                out.push(Picked { drop: d.clone(), amount });
            }
        }
        runs += 1;
        if !out.is_empty() || runs >= 10 {
            break;
        }
    }
    out
}

/// How many items one opening gives: `MinItems`, or with a larger `MaxItems` a random 1..MaxItems (Java's
/// `rand.nextInt(max) + 1`, which ignores the minimum).
pub fn item_count(group: &LootGroup, rng: &mut dyn Rng) -> i32 {
    if group.max_items > group.min_items {
        rng.next_int(group.max_items) + 1
    } else {
        group.min_items
    }
}

/// `getTrashWeight`: the trash group's weight a bag of this group adds at a fortune level.
pub fn trash_weight(groups: &LootGroups, group: &LootGroup, fortune: i32) -> i32 {
    if group.id == 0 || !group.combine_with_trash {
        return 0;
    }
    groups.get(group.trash_group).map_or(0, |t| recalc_weight_by_fortune(t.max_weight(), fortune))
}

/// `calcPercentageFromWeight(Drop, LootGroup, FortuneLevel)`, rounded to hundredths.
pub fn percentage(groups: &LootGroups, group: &LootGroup, weight: i32, fortune: i32) -> f64 {
    let total = f64::from(group.max_weight() + trash_weight(groups, group, fortune));
    let p = 100.0 / total * f64::from(weight);
    (p * 100.0).round() / 100.0
}

/// The drop groups of a group, as the recipe viewer lists them: each drop on its own, or an item group's drops
/// together, in first-seen order.
pub fn drop_groups(group: &LootGroup) -> Vec<Vec<&Drop>> {
    let mut out: Vec<Vec<&Drop>> = Vec::new();
    'outer: for d in &group.drops {
        if d.item_group().is_empty() {
            out.push(vec![d]);
            continue;
        }
        for g in out.iter_mut() {
            if g[0].item_group().eq_ignore_ascii_case(d.item_group()) {
                g.push(d);
                continue 'outer;
            }
        }
        out.push(vec![d]);
    }
    out
}

/// A problem `verify` found. `fatal` ones keep the new file from loading.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub message: String,
    pub fatal: bool,
}

/// `VerifyConfig`: unique ids and names; for the local file also that every drop's item exists (`item_ok`) and its
/// tag parses (`nbt_ok`), and an empty group gets a cookie (Java fills the first empty group and stops checking
/// there). `skip_unknown_items` (this port's option, off by default) drops a missing item's entry instead of refusing
/// the file.
pub fn verify(
    groups: &mut LootGroups,
    local: bool,
    skip_unknown_items: bool,
    item_ok: &mut dyn FnMut(&str) -> bool,
    nbt_ok: &mut dyn FnMut(&str) -> bool,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut ids = Vec::new();
    let mut names: Vec<Option<String>> = Vec::new();
    for g in groups.groups.iter_mut() {
        if ids.contains(&g.id) {
            problems.push(Problem { message: format!("[LootBags] LootGroup ID {} already exists!", g.id), fatal: true });
            break;
        }
        ids.push(g.id);
        if names.contains(&g.name) {
            problems.push(Problem {
                message: format!("[LootBags] LootGroup with the Name {} already exists!", g.name()),
                fatal: true,
            });
            break;
        }
        names.push(g.name.clone());
        if !local {
            continue;
        }
        if g.drops.is_empty() {
            problems.push(Problem {
                message: format!("[LootBags] LootGroup ID {} is empty. Adding dummy item", g.id),
                fatal: false,
            });
            g.drops.push(Drop {
                identifier: Some("cookiedropbecauseempty".into()),
                item_name: Some("minecraft:cookie".into()),
                amount: 1,
                nbt: Some(String::new()),
                chance: 100,
                item_group: Some(String::new()),
                limited_drop_count: 0,
                random_amount: false,
            });
            break;
        }
        let mut keep = Vec::with_capacity(g.drops.len());
        for d in g.drops.drain(..) {
            let mut ok = true;
            if !item_ok(d.item_name()) {
                problems.push(Problem {
                    message: format!("[LootBags] In ItemDropID: [{}], can't find item [{}]", d.identifier(), d.item_name()),
                    fatal: !skip_unknown_items,
                });
                ok = !skip_unknown_items;
            }
            if !d.nbt().is_empty() && !nbt_ok(d.nbt()) {
                problems.push(Problem {
                    message: format!("[LootBags] In ItemDropID: [{}], NBTTag is invalid", d.identifier()),
                    fatal: !skip_unknown_items,
                });
                ok = ok && !skip_unknown_items;
            }
            if ok || !skip_unknown_items {
                keep.push(d);
            }
        }
        g.drops = keep;
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed sequence of numbers (doubles in 0..1, ints by modulo).
    struct Seq(Vec<f64>, usize);

    impl Rng for Seq {
        fn next_double(&mut self) -> f64 {
            let v = self.0[self.1 % self.0.len()];
            self.1 += 1;
            v
        }
        fn next_int(&mut self, bound: i32) -> i32 {
            ((self.next_double() * f64::from(bound)) as i32).min(bound - 1)
        }
    }

    fn drop(id: &str, chance: i32) -> Drop {
        Drop { identifier: Some(id.into()), item_name: Some("minecraft:stone".into()), amount: 1, chance, ..Drop::default() }
    }

    fn groups() -> LootGroups {
        let mut trash = LootGroup::new(0, "trash", 0, 1, 1, false);
        trash.drops = vec![drop("t1", 30), drop("t2", 30)];
        let mut g = LootGroup::new(5, "five", 2, 1, 1, true);
        g.drops = vec![drop("a", 40)];
        LootGroups { groups: vec![trash, g] }
    }

    #[test]
    fn fortune_weights() {
        assert_eq!(recalc_weight_by_fortune(100, 0), 100);
        assert_eq!(recalc_weight_by_fortune(100, 1), 67);
        assert_eq!(recalc_weight_by_fortune(100, 2), 34);
        assert_eq!(recalc_weight_by_fortune(100, 3), 0);
        assert_eq!(recalc_weight_by_fortune(30, 1), 21);
    }

    #[test]
    fn merging() {
        let g = groups();
        let m = merged_group(&g, 5, 0, true).unwrap();
        assert_eq!(m.drops.len(), 3);
        assert_eq!(m.max_weight(), 100);
        let f1 = merged_group(&g, 5, 1, true).unwrap();
        assert_eq!(f1.max_weight(), 40 + 21 + 21);
        let f3 = merged_group(&g, 5, 3, true).unwrap();
        assert_eq!(f3.drops.len(), 1);
        // Fortune bags off: fortune III still zeroes the trash weights, but the drops stay.
        let off = merged_group(&g, 5, 3, false).unwrap();
        assert_eq!((off.drops.len(), off.max_weight()), (3, 40));
        assert!(merged_group(&g, 9, 0, true).is_none());
    }

    #[test]
    fn percentages() {
        let g = groups();
        let five = g.get(5).unwrap();
        assert_eq!(percentage(&g, five, 40, 0), 40.0);
        assert_eq!(percentage(&g, five, 40, 3), 100.0);
        // The trash group's whole weight (60) is cut: 60 - floor(19.8) = 41.
        assert_eq!(percentage(&g, five, 40, 1), 49.38);
        let trash = g.get(0).unwrap();
        assert_eq!(percentage(&g, trash, 30, 0), 50.0);
    }

    #[test]
    fn item_groups_drop_together() {
        let mut g = LootGroup::new(1, "g", 0, 1, 1, false);
        let mut a = drop("a", 10);
        a.item_group = Some("Set".into());
        let mut b = drop("b", 10);
        b.item_group = Some("set".into());
        g.drops = vec![a, b, drop("c", 10)];
        let first = &g.drops[0];
        assert_eq!(item_group_drops(&g, first).len(), 2);
        assert_eq!(item_group_drops(&g, &g.drops[2]).len(), 1);
        assert_eq!(drop_groups(&g).len(), 2);
        let mut rng = Seq(vec![0.1], 0);
        let picked = random_loot(&g, &mut rng, &mut |_| true, &mut |_| true);
        assert_eq!(picked.len(), 2);
    }

    #[test]
    fn limits_and_retries() {
        let mut g = LootGroup::new(1, "g", 0, 1, 1, false);
        g.drops = vec![drop("a", 10)];
        let mut rng = Seq(vec![0.5], 0);
        let mut asked = 0;
        let picked = random_loot(&g, &mut rng, &mut |_| {
            asked += 1;
            false
        }, &mut |_| true);
        assert!(picked.is_empty());
        assert_eq!(asked, 10);
    }

    #[test]
    fn weighted_pick() {
        let mut g = LootGroup::new(1, "g", 0, 1, 1, false);
        g.drops = vec![drop("a", 10), drop("b", 30)];
        let pick = |r: f64| {
            let mut rng = Seq(vec![r], 0);
            random_loot(&g, &mut rng, &mut |_| true, &mut |_| true)[0].drop.identifier().to_owned()
        };
        assert_eq!(pick(0.2), "a");
        assert_eq!(pick(0.25), "a");
        assert_eq!(pick(0.3), "b");
    }

    #[test]
    fn random_amounts() {
        let mut g = LootGroup::new(1, "g", 0, 1, 1, false);
        let mut d = drop("a", 10);
        d.amount = 5;
        d.random_amount = true;
        g.drops = vec![d];
        let mut rng = Seq(vec![0.0, 0.99], 0);
        assert_eq!(random_loot(&g, &mut rng, &mut |_| true, &mut |_| true)[0].amount, 5);
    }

    #[test]
    fn counts() {
        let mut g = LootGroup::new(1, "g", 0, 3, 3, false);
        let mut rng = Seq(vec![0.99], 0);
        assert_eq!(item_count(&g, &mut rng), 3);
        g.min_items = 2;
        g.max_items = 4;
        assert_eq!(item_count(&g, &mut rng), 4);
        let mut low = Seq(vec![0.0], 0);
        assert_eq!(item_count(&g, &mut low), 1);
    }

    #[test]
    fn verification() {
        let mut g = groups();
        let problems = verify(&mut g, true, false, &mut |_| true, &mut |_| true);
        assert!(problems.is_empty());
        let mut dup = groups();
        dup.groups[1].id = 0;
        assert!(verify(&mut dup, true, false, &mut |_| true, &mut |_| true)[0].fatal);
        let mut empty = groups();
        empty.groups[1].drops.clear();
        let p = verify(&mut empty, true, false, &mut |_| true, &mut |_| true);
        assert!(!p[0].fatal);
        assert_eq!(empty.groups[1].drops[0].item_name(), "minecraft:cookie");
        let mut missing = groups();
        assert!(verify(&mut missing, true, false, &mut |n| n != "minecraft:stone", &mut |_| true)[0].fatal);
        let mut skipped = groups();
        let p = verify(&mut skipped, true, true, &mut |n| n != "minecraft:stone", &mut |_| true);
        assert!(p.iter().all(|p| !p.fatal));
        assert!(skipped.groups[0].drops.is_empty());
        // The client's copy skips the item checks.
        let mut remote = groups().reduced();
        assert!(verify(&mut remote, false, false, &mut |_| false, &mut |_| false).is_empty());
    }

    #[test]
    fn sample() {
        let s = sample_config();
        assert_eq!(s.groups.len(), 2);
        assert_eq!(s.get(1).unwrap().drops.len(), 2);
        assert_eq!(s.get(0).unwrap().drops[0].item_name(), "minecraft:coal:1");
    }
}
