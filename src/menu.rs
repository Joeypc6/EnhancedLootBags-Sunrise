//! `ContainerLootBag` and `GuiLootBag`: a creative player sneaking with a bag sees its group's loot, 12 by 9 (Java's
//! `FakeLootBagInventory`: nothing can be put in or taken), above their inventory, on `lootbaggui.png`. Each item's
//! tooltip carries its drop information (`LootGroupsHandler.onToolTip`: id, amount, random, limit, weight, item group,
//! the trash merge and the drop chance at Fortune 0 to III).
//!
//! The menu is a blockless mod menu (`enhancedlootbags:lootbag`) with the player's inventory only. The loot is display
//! data, not slots: the server sends it with the opening (`ModMenuOpen::extra`) and the screen draws it, so it can
//! never be clicked out. The held bag's slot is locked as `slotClick` locks it.

use crate::bag;
use crate::items;
use crate::model::{self, Drop};
use crate::snbt;
use crate::state;
use mod_api::*;
use std::sync::Mutex;

pub const MENU: &str = "enhancedlootbags:lootbag";
const SIZE: [f32; 2] = [238.0, 256.0];
const ROWS: usize = 9;
const COLUMNS: usize = 12;
const SLOTS: usize = ROWS * COLUMNS;
const START: [f32; 2] = [12.0, 8.0];
/// `bindPlayerInventory(.., 238, 256)`: `(238 - 162) / 2 + 1` across, `256 - 4 * 18 - 10` down.
const INV: [f32; 2] = [39.0, 174.0];
const OFF_HAND: i32 = -106;

fn j(s: &str) -> JavaString {
    JavaString::from(s)
}

/// One shown drop: its stack and what the tooltip says about it (`addDropInformationNBT`).
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub item: Compound,
    pub id: String,
    pub group: String,
    pub amount: i32,
    pub limit: i32,
    pub weight: i32,
    pub random: bool,
    pub trash: bool,
    pub chance: [f64; 4],
}

impl Shown {
    fn to_tag(&self) -> Tag {
        let mut c = Compound::new();
        c.insert(j("item"), Tag::Compound(self.item.clone()));
        c.insert(j("LBDID"), Tag::String(j(&self.id)));
        c.insert(j("LBDGroup"), Tag::String(j(&self.group)));
        c.insert(j("LBDAmount"), Tag::Int(self.amount));
        c.insert(j("LBDLimit"), Tag::Int(self.limit));
        c.insert(j("LBDWeight"), Tag::Int(self.weight));
        c.insert(j("LBDRnd"), Tag::Byte(i8::from(self.random)));
        c.insert(j("LBDTrash"), Tag::Byte(i8::from(self.trash)));
        for (i, p) in self.chance.iter().enumerate() {
            c.insert(j(&format!("LBDCF{i}")), Tag::Double(p.to_bits()));
        }
        Tag::Compound(c)
    }

    fn from_tag(t: &Tag) -> Option<Shown> {
        let s = |k: &str| match t.get(k) {
            Some(Tag::String(v)) => v.to_string_lossy(),
            _ => String::new(),
        };
        let i = |k: &str| match t.get(k) {
            Some(Tag::Int(v)) => *v,
            Some(Tag::Byte(v)) => i32::from(*v),
            _ => 0,
        };
        let d = |k: &str| match t.get(k) {
            Some(Tag::Double(v)) => f64::from_bits(*v),
            _ => 0.0,
        };
        let Some(Tag::Compound(item)) = t.get("item") else { return None };
        Some(Shown {
            item: item.clone(),
            id: s("LBDID"),
            group: s("LBDGroup"),
            amount: i("LBDAmount"),
            limit: i("LBDLimit"),
            weight: i("LBDWeight"),
            random: i("LBDRnd") != 0,
            trash: i("LBDTrash") != 0,
            chance: [d("LBDCF0"), d("LBDCF1"), d("LBDCF2"), d("LBDCF3")],
        })
    }

    /// The tooltip's lines (`onToolTip`, yamcore's `__x` codes as `§x`).
    pub fn lines(&self) -> Vec<String> {
        let b = |v: bool| if v { "true" } else { "false" };
        vec![
            " ".into(),
            "§b§6 == Drop Information == §r".into(),
            format!("§lDropID :§r {}", self.id),
            format!("§lAmount :§r {}", self.amount),
            format!("§lRandom :§r {}", b(self.random)),
            format!("§lLimit  :§r {}", self.limit),
            format!("§lWeight :§r {}", self.weight),
            format!("§lIGroup :§r {}", self.group),
            "§b§6 == Trash/Fortune Behavior == §r".into(),
            format!("§lMerges w Trash   :§r {}", b(self.trash)),
            format!(
                "§lDrop % (F0/1/2/3):§r {:.2} | {:.2} | {:.2} | {:.2}",
                self.chance[0], self.chance[1], self.chance[2], self.chance[3]
            ),
        ]
    }
}

/// The opening's bytes: the locked inventory slot, then the shown drops as SNBT.
pub fn encode(locked: i32, shown: &[Shown]) -> Vec<u8> {
    let mut out = locked.to_le_bytes().to_vec();
    out.extend_from_slice(snbt::write(&Tag::List(shown.iter().map(Shown::to_tag).collect())).as_bytes());
    out
}

pub fn decode(bytes: &[u8]) -> (Option<i32>, Vec<Shown>) {
    if bytes.len() < 4 {
        return (None, Vec::new());
    }
    let locked = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let text = String::from_utf8_lossy(&bytes[4..]);
    let shown = match snbt::parse(&text) {
        Ok(Tag::List(items)) => items.iter().filter_map(Shown::from_tag).collect(),
        _ => Vec::new(),
    };
    (Some(locked), shown)
}

/// `createFakeInventoryFromID`: the group's drops (up to 108), each with its drop information.
fn shown_for(host: &dyn Host, group_id: i32) -> Vec<Shown> {
    let Some((groups, group)) = state::with(|s| s.groups.get(group_id).cloned().map(|g| (s.groups.clone(), g))).flatten()
    else {
        state::log(&format!("LootGroup for ID {group_id} returned null"));
        return Vec::new();
    };
    let mut out = Vec::new();
    for d in &group.drops {
        if out.len() >= SLOTS {
            state::log(&format!(
                "Warning: LootBagID {group_id} contains more items than the GUI can currently display! ({SLOTS}) The result will be truncated"
            ));
            break;
        }
        let Some(stack) = items::stack(host, d, d.amount) else {
            state::log(&format!("Unable to generate ItemStack for drop ID {} ({})", d.identifier(), d.item_name()));
            continue;
        };
        let Some(item) = stack.to_nbt(host) else { continue };
        out.push(shown(&groups, &group, d, item));
    }
    out
}

fn shown(groups: &model::LootGroups, group: &model::LootGroup, d: &Drop, item: Compound) -> Shown {
    Shown {
        item,
        id: d.identifier().to_owned(),
        group: if d.item_group().is_empty() { "- no group -".into() } else { d.item_group().to_owned() },
        amount: d.amount,
        limit: d.limited_drop_count,
        weight: d.chance,
        random: d.random_amount,
        trash: group.combine_with_trash,
        chance: std::array::from_fn(|f| model::percentage(groups, group, d.chance, f as i32)),
    }
}

fn menu_key(host: &dyn Host) -> Option<MenuKey> {
    host.menu_keys().into_iter().find(|k| k.id(host).is_some_and(|n| n.as_str() == MENU))
}

/// `player.openGui(.., GUI_LOOTBAG, ..)`.
pub fn open(host: &mut dyn ServerHost, player: u128, hand: Hand, group: i32) {
    let Some(key) = menu_key(&*host) else {
        state::log("no menu type enhancedlootbags:lootbag");
        return;
    };
    let shown = shown_for(&*host, group);
    let locked = match hand {
        Hand::Off => OFF_HAND,
        Hand::Main => host.player(player).and_then(|p| p.selected_slot(&*host)).unwrap_or(0) as i32,
    };
    let mut request = ModMenuOpen::new(key, Text::literal(""));
    request.opening_hand = Some(hand);
    request.extra = encode(locked, &shown);
    let Some(p) = host.player(player) else { return };
    if let Err(e) = p.open_mod_menu(host, request) {
        state::log(&format!("the loot bag's menu did not open: {e:?}"));
    }
    with_locks(|l| {
        l.retain(|(u, _)| *u != player);
        l.push((player, locked));
    });
}

/// The held bag's slot, per player (server) and for the open screen (client, `u128::MAX`).
static LOCKS: Mutex<Vec<(u128, i32)>> = Mutex::new(Vec::new());

fn with_locks<R>(f: impl FnOnce(&mut Vec<(u128, i32)>) -> R) -> R {
    let mut g = LOCKS.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

/// The player's locked slot: the server's record for them, else (a client) the open screen's.
fn locked_slot(player: Option<u128>) -> Option<i32> {
    with_locks(|l| {
        let mine = player.and_then(|who| l.iter().find(|(u, _)| *u == who));
        mine.or_else(|| l.iter().find(|(u, _)| *u == u128::MAX)).map(|(_, s)| *s)
    })
}

/// The menu's Part (`ContainerLootBag`).
pub struct LootBagMenu;

#[mod_api::sunrise_part]
impl MenuPart for LootBagMenu {
    /// `slotClick`: the held bag can't be picked up or swapped while its list is open.
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Player) {
            return;
        }
        let Some(locked) = locked_slot(event.context.player) else { return };
        let index = if locked == OFF_HAND { 40 } else { locked as usize };
        if event.slot == index {
            event.may_pickup = false;
            event.may_place = false;
        }
    }

    /// `canInteractWith`: always.
    fn menu_still_valid(&self, _cx: &dyn LoopContext, event: &mut MenuStillValidEvent<'_>) {
        event.valid = true;
    }

    fn menu_removed(&self, _host: &mut dyn ServerHost, event: &mut MenuRemovedEvent<'_>) {
        let who = event.uuid;
        with_locks(|l| l.retain(|(u, _)| *u != who));
    }
}

// ---- Client: the screen

/// What the open screen shows.
static SHOWN: Mutex<Vec<(Shown, Option<ItemStack>)>> = Mutex::new(Vec::new());

fn cell(i: usize) -> [f32; 2] {
    [START[0] + 18.0 * (i % COLUMNS) as f32, START[1] + 18.0 * (i / COLUMNS) as f32]
}

fn hovered(at: [f32; 2]) -> Option<usize> {
    let count = SHOWN.lock().map(|s| s.len()).unwrap_or(0);
    (0..count).find(|&i| {
        let [x, y] = cell(i);
        at[0] >= x - 1.0 && at[0] < x + 17.0 && at[1] >= y - 1.0 && at[1] < y + 17.0
    })
}

pub fn layout() -> MenuScreenLayout {
    MenuScreenLayout {
        width: SIZE[0],
        height: SIZE[1],
        slots: Vec::new(),
        inventory_x: INV[0],
        inventory_y: INV[1],
        own_labels: true,
        own_background: true,
        ..MenuScreenLayout::default()
    }
}

pub fn screen(host: &dyn ClientHost, open: MenuScreenOpen<'_>) -> Option<MenuScreen> {
    if open.menu != MENU {
        return None;
    }
    let (locked, shown) = decode(open.extra);
    with_locks(|l| {
        l.retain(|(u, _)| *u != u128::MAX);
        if let Some(s) = locked {
            l.push((u128::MAX, s));
        }
    });
    let stacks: Vec<(Shown, Option<ItemStack>)> =
        shown.into_iter().map(|s| { let st = ItemStack::from_nbt(host, &s.item); (s, st) }).collect();
    if let Ok(mut g) = SHOWN.lock() {
        *g = stacks;
    }
    Some(
        MenuScreen::new(layout())
            .with_draw(|_host, frame, d| draw(d, frame.origin, frame.at))
            .with_tooltip(|host, frame, _slot, lines| {
                if !lines.is_empty() {
                    return;
                }
                let Some(i) = hovered(frame.at) else { return };
                let Some((shown, stack)) = SHOWN.lock().ok().and_then(|g| g.get(i).cloned()) else { return };
                if let Some(stack) = stack {
                    let tips = ItemResource::of(&stack).tooltip(host, false, false).unwrap_or_default();
                    lines.extend(tips.into_iter().filter_map(|l| match l {
                        TooltipElement::Text(t, c) => Some((t, c)),
                        _ => None,
                    }));
                }
                for l in shown.lines() {
                    lines.push((Text::literal(l), u32::MAX));
                }
            }),
    )
}

fn draw(d: &mut dyn DrawContext, o: [f32; 2], mouse: [f32; 2]) {
    d.sprite("enhancedlootbags:gui/lootbaggui", [0.0, 0.0, SIZE[0], SIZE[1]], [o[0], o[1], SIZE[0], SIZE[1]], None);
    let shown = SHOWN.lock().map(|g| g.clone()).unwrap_or_default();
    for (i, (_, stack)) in shown.iter().enumerate() {
        let [x, y] = cell(i);
        if let Some(stack) = stack {
            d.gui_draw_item_with(stack, [o[0] + x, o[1] + y], None);
        }
    }
    if let Some(i) = hovered(mouse) {
        let [x, y] = cell(i);
        // The slot highlight GuiContainer draws over a hovered slot.
        d.fill([o[0] + x, o[1] + y, 16.0, 16.0], 0x80FF_FFFF);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_bytes_round_trip() {
        let mut item = Compound::new();
        item.insert(j("id"), Tag::String(j("minecraft:diamond")));
        item.insert(j("count"), Tag::Int(3));
        let s = Shown {
            item,
            id: "abc".into(),
            group: "- no group -".into(),
            amount: 3,
            limit: 5,
            weight: 100,
            random: true,
            trash: false,
            chance: [50.0, 60.5, 70.25, 100.0],
        };
        let bytes = encode(4, std::slice::from_ref(&s));
        let (locked, back) = decode(&bytes);
        assert_eq!(locked, Some(4));
        assert_eq!(back, vec![s.clone()]);
        assert!(s.lines()[10].ends_with("50.00 | 60.50 | 70.25 | 100.00"));
    }

    #[test]
    fn grid() {
        assert_eq!(cell(0), [12.0, 8.0]);
        assert_eq!(cell(13), [30.0, 26.0]);
        assert_eq!(cell(107), [12.0 + 18.0 * 11.0, 8.0 + 18.0 * 8.0]);
        let _ = bag::BAG;
    }
}
