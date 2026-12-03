//! `LootBagCommand`: `/lootbags` (alias `/lbag`) for operators in creative mode and the server console.
//!
//! - `reload`: reads `LootBags.xml` again and sends the new groups to every player;
//! - `addloot <group> [<amount> <chance> <limit> <random>]`: the held stack becomes a drop of the group;
//! - `addinventory <group> [...]`: every stack in the main inventory does;
//! - `addgroup <id> [<rarity> <min> <max>]`: a new group.
//!
//! The arguments are read as the Java command reads them (one greedy text), with its messages.

use crate::bag;
use crate::items;
use crate::model::{Drop, LootGroup};
use crate::state;
use mod_api::*;

/// The command's names: Java's `getCommandName` and its alias.
pub const NAMES: [&str; 2] = ["lootbags", "lbag"];

pub fn commands() -> Vec<CommandRegistration> {
    let mut out = Vec::new();
    for name in NAMES {
        // Level 2 (an operator); the creative check is the executor's, as `canCommandSenderUseCommand`.
        out.push(Command::op(name, 2).executes(|host, source, _| run(host, source, "")));
        out.push(Command::op(&format!("{name} <args:text>"), 2).executes(|host, source, inv| {
            let args = match inv.argument("args") {
                Some(CommandArgumentValue::String(s)) => s.clone(),
                _ => String::new(),
            };
            run(host, source, &args)
        }));
    }
    out
}

fn coloured(text: impl Into<String>, colour: &str) -> Text {
    bag::coloured(Text::literal(text), colour)
}

fn say(host: &mut dyn ServerHost, line: Text) {
    let _ = host.commands().feedback(line, false);
}

fn info(host: &mut dyn ServerHost, s: impl Into<String>) {
    say(host, coloured(s, "green"));
}

fn error(host: &mut dyn ServerHost, s: impl Into<String>) {
    say(host, coloured(s, "red"));
}

fn plain(host: &mut dyn ServerHost, s: impl Into<String>) {
    say(host, Text::literal(s));
}

fn run(host: &mut dyn ServerHost, source: &CommandSource, args: &str) -> Result<i32, Box<Text>> {
    bag::ensure_loaded(&*host);
    let player = match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    };
    // `canCommandSenderUseCommand`: an opped player in creative, or the server.
    if let Some(p) = player
        && !p.is_creative(&*host).unwrap_or(false)
    {
        return Err(Box::new(Text::literal("You do not have permission to use this command.")));
    }
    let args: Vec<&str> = args.split_whitespace().collect();
    if args.is_empty() {
        if player.is_none() {
            plain(host, "Command can only be executed ingame");
        } else {
            info(host, "Check the readme for usage");
        }
        return Ok(1);
    }
    let sub = args[0];
    if sub.eq_ignore_ascii_case("reload") {
        if crate::reload_and_send(host) {
            info(host, "Reload successful");
        } else {
            error(host, "Reload failed");
        }
        return Ok(1);
    }
    let Some(p) = player else {
        plain(host, "You have to execute this command ingame");
        return Ok(1);
    };
    let held = ItemPlace::PlayerHand { player: p.uuid(), hand: Hand::Main }.with_stack(host, |v| v.project()).flatten();
    let Some(held) = held else {
        plain(host, "Pickup an item first");
        return Ok(1);
    };
    match parse(&args) {
        Err(()) => error(host, "Unknown error occoured"),
        Ok(Sub::Loot { group, amount, chance, limit, random, inventory, ok }) => {
            if !ok {
                error(host, "Some flags are wrong. Make sure to read the readme");
                return Ok(1);
            }
            if state::with(|s| s.groups.get(group).is_some()) != Some(true) {
                error(host, format!("LootGroup ID {group} is unknown"));
                return Ok(1);
            }
            let stacks: Vec<ItemStack> = if inventory {
                let uuid = p.uuid();
                (0..36).filter_map(|slot| ItemPlace::PlayerSlot { player: uuid, slot }.with_stack(host, |v| v.project()).flatten()).collect()
            } else {
                vec![held]
            };
            for st in stacks {
                let Some(id) = items::stack_id(&*host, &st) else { continue };
                let drop = Drop {
                    identifier: Some(new_uuid()),
                    item_name: Some(id.clone()),
                    amount,
                    nbt: Some(items::stack_tag(&st)),
                    chance,
                    item_group: Some(String::new()),
                    limited_drop_count: limit,
                    random_amount: random,
                };
                let saved = state::with(|s| {
                    if let Some(g) = s.groups.get_mut(group) {
                        g.drops.push(drop);
                    }
                    state::save(&s.config_dir, &s.groups)
                });
                let _ = saved;
                info(host, format!("Item {id} added to LootGroup ID {group} "));
            }
        }
        Ok(Sub::Group { id, rarity, min, max, ok }) => {
            if !ok {
                error(host, "Some flags are wrong. Make sure to read the readme");
                return Ok(1);
            }
            let name = format!("Unnamed group {id}");
            let added = state::with(|s| {
                if s.groups.get(id).is_some() {
                    return false;
                }
                s.groups.groups.push(LootGroup::new(id, &name, rarity, min, max, true));
                state::save(&s.config_dir, &s.groups);
                true
            })
            .unwrap_or(false);
            if added {
                info(host, format!("New group added (ID: {id} Name: {name})"));
            } else {
                error(host, format!("LootGroup ID {id} is already in use"));
            }
        }
        Ok(Sub::None) => {}
    }
    Ok(1)
}

#[derive(Debug, PartialEq)]
enum Sub {
    Loot { group: i32, amount: i32, chance: i32, limit: i32, random: bool, inventory: bool, ok: bool },
    Group { id: i32, rarity: i32, min: i32, max: i32, ok: bool },
    None,
}

/// The Java command's argument rules (`Integer.parseInt` failures are its "Unknown error").
fn parse(args: &[&str]) -> Result<Sub, ()> {
    let num = |i: usize| args.get(i).ok_or(())?.parse::<i32>().map_err(|_| ());
    let sub = args[0];
    if sub.eq_ignore_ascii_case("addloot") || sub.eq_ignore_ascii_case("addinventory") {
        let group = num(1)?;
        let (mut amount, mut chance, mut limit, mut random) = (1, 100, 0, 0);
        let mut ok = (0..=32767).contains(&group);
        if args.len() == 6 {
            amount = num(2)?;
            chance = num(3)?;
            limit = num(4)?;
            random = num(5)?;
            if !(1..=64).contains(&amount) || !(1..=255).contains(&chance) || limit < 0 || chance > 255 {
                ok = false;
            }
            if !(0..=1).contains(&random) {
                ok = false;
            }
        }
        return Ok(Sub::Loot {
            group,
            amount,
            chance,
            limit,
            random: random == 1,
            inventory: sub.eq_ignore_ascii_case("addinventory"),
            ok,
        });
    }
    if sub.eq_ignore_ascii_case("addgroup") {
        let id = num(1)?;
        let (mut rarity, mut min, mut max) = (0, 1, 1);
        let mut ok = (0..=32767).contains(&id);
        if args.len() == 5 {
            rarity = num(2)?;
            min = num(3)?;
            max = num(4)?;
            if min > max || min < 1 || max < 1 || !(0..4).contains(&rarity) {
                ok = false;
            }
        }
        return Ok(Sub::Group { id, rarity, min, max, ok });
    }
    Ok(Sub::None)
}

/// `UUID.randomUUID().toString()`.
fn new_uuid() -> String {
    let mut rng = crate::model::XorShift::from_clock();
    use crate::model::Rng;
    let hi = (rng.next_double() * (u64::MAX as f64)) as u64;
    let lo = (rng.next_double() * (u64::MAX as f64)) as u64 ^ std::process::id() as u64;
    // Version 4, variant 2.
    let v = ((u128::from(hi) << 64) | u128::from(lo)) & !(0xF000u128 << 64) | (0x4000u128 << 64);
    let v = v & !(0xC000_0000_0000_0000u128) | 0x8000_0000_0000_0000u128;
    state::uuid_string(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments() {
        assert_eq!(
            parse(&["addloot", "5"]).unwrap(),
            Sub::Loot { group: 5, amount: 1, chance: 100, limit: 0, random: false, inventory: false, ok: true }
        );
        assert!(matches!(parse(&["addloot", "5", "65", "1", "0", "0"]).unwrap(), Sub::Loot { ok: false, .. }));
        assert!(matches!(parse(&["addinventory", "5", "2", "10", "3", "1"]).unwrap(), Sub::Loot { ok: true, inventory: true, random: true, .. }));
        assert!(parse(&["addloot", "x"]).is_err());
        assert!(parse(&["addloot"]).is_err());
        assert_eq!(parse(&["addgroup", "7", "2", "1", "3"]).unwrap(), Sub::Group { id: 7, rarity: 2, min: 1, max: 3, ok: true });
        assert!(matches!(parse(&["addgroup", "7", "4", "1", "3"]).unwrap(), Sub::Group { ok: false, .. }));
        assert!(matches!(parse(&["addgroup", "7", "0", "3", "1"]).unwrap(), Sub::Group { ok: false, .. }));
        assert_eq!(parse(&["other"]).unwrap(), Sub::None);
        let u = new_uuid();
        assert_eq!(u.len(), 36);
        assert_eq!(&u[14..15], "4");
    }
}
