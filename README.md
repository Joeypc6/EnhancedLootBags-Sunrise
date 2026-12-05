# Enhanced LootBags for Sunrise

![Enhanced LootBags icon](icon.png)

![Creative loot list showing the drops in a loot group](docs/images/capture-1.jpg)

![Creative tab with loot bags for each group](docs/images/capture-2.jpg)

![Loot bag tooltip showing the group's name](page/3-bag-tooltip.jpg)

![Fortune III loot bag tooltip](page/4-fortune-tooltip.jpg)


Loot bags for quests and servers. Right-click a bag to open it: its loot group decides what drops.

A port of [Enhanced LootBags](https://github.com/GTNewHorizons/EnhancedLootBags) (Namikon, GT: New Horizons; GPL-3.0) to [Sunrise](https://playsunrise.net) (Minecraft Java 26.3). The code is a Rust rewrite of the 1.7.10 original; the texture, GUI art, sound and language files are the original mod's. See `LICENSE` and `NOTICE`.

What it does:

- One item, `enhancedlootbags:lootbag`, one bag per loot group (`LootGroup` in its custom data, the original's metadata), named `LootBag (<group>)` in the group's rarity colour.
- Loot groups in `config/EnhancedLootBags/LootBags.xml`, in the original's own format: GT: New Horizons' file is read in that format; its drops from other mods need name mappings, or `SkipUnknownItems=true` to leave them out. Weighted drops, item groups that drop together, random amounts, NBT, and drops each player can only get a few times.
- Trash groups mixed into a group's loot; Fortune I and II bags cut the trash by a third each, Fortune III removes it.
- 1.7.10 item names and NBT are translated to 26.3 (vanilla's Flattening, potions, spawn eggs, names, lore, enchantments); other mods' names map in `ItemNames.txt`.
- Creative players sneak-click a bag to see its whole loot list with each drop's chances.
- `/lootbags` (`/lbag`) for operators: `reload` (sent to every player at once), `addloot`, `addinventory`, `addgroup`.
- Built-in JEI, when enabled, shows a LootBag page per group (the original's NEI page). Optional GuideME provides the W guide and `/enhancedlootbags` commands menu.

Differences from the original:

- The bag's group is kept in its custom data, not metadata (26.3 has none): `/give @s enhancedlootbags:lootbag[custom_data={LootGroup:5}]`. See `GTNH-COMPAT.md`.
- A group's own icon (`LootbagIcon`) comes from a resource pack's item model, through the `enhancedlootbags:icon` select property.

## Config files (`config/EnhancedLootBags/`)

- `LootBags.xml`: the loot groups (see `GTNH-COMPAT.md` for every attribute). Written with a sample when missing.
- `enhancedlootbags.cfg`: `B:AllowFortuneBags` (default true) and `B:SkipUnknownItems` (this port's, default false).
- `ItemNames.txt`: 1.7.10 item names of other mods mapped to 26.3 ids.

## Status and known issues

An early version. [PARITY.md](PARITY.md) lists every feature against the original with its test status; the
[project page](https://joeypc6.github.io/EnhancedLootBags-Sunrise/#known-issues) lists the known issues.

## Building

A Sunrise native mod: `cargo sunrise-mod check`, `cargo test --lib`, `cargo sunrise-mod build`. Pinned to Sunrise
Dev `814d486`. Optional integrations: Sunrise's built-in `jei` (^26.3) and `guideme` (^0.1).

## Licence

GPL-3.0-or-later, as the original. Sunrise port by Joeypc6; Enhanced LootBags by Stefan 'Namikon' Thomanek and the
GTNewHorizons contributors. See `NOTICE`.
