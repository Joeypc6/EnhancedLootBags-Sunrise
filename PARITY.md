# Parity with Enhanced LootBags (1.7.10)

Parity: **52%** (33 of 64 rows are Same). Audited 2026-12-05.
Differs: 11. Missing: 2. Untested: 18. Engine-blocked: 0.

Compared with [GTNewHorizons/EnhancedLootBags](https://github.com/GTNewHorizons/EnhancedLootBags) at `c510081`.
The mod has no blocks, machines, crafting recipes or world generation.

## What the evidence covers

- **In game, earlier build:** a scripted run on 2026-11-29 (28 of 28 checks, and screenshots) on Sunrise `54595dff31`.
  It predates the move of the loot group into custom data and the update to Sunrise Dev 814d486.
  `tests/ingame.sh` is that script.
- **Unit test:** the 28 unit tests, run on the current source for Sunrise Dev 814d486.
- **No in-game run of the current source is recorded.** It passes the build and release checks, but a row marked
  Same rests on the evidence named, not on a game test of today's code.

| Area | Feature | Status | Evidence or difference |
|---|---|---|---|
| Bag item | Item `enhancedlootbags:lootbag` | Same | In game, earlier build |
| Bag item | Loot group stored in item metadata | Differs | Stored as `LootGroup` in `minecraft:custom_data` |
| Bag item | Generic bag texture | Same | In game, earlier build |
| Bag item | Per-group icon (`LootbagIcon`) | Differs | Needs a resource pack item model; not checked in game |
| Bag item | Name `LootBag (<group>)`, including Default and Error | Same | In game, earlier build |
| Bag item | Name colour from the group's rarity | Same | In game, earlier build |
| Bag item | Tooltip: no Fortune needed / not Fortuned | Same | In game, earlier build |
| Bag item | Tooltip: percentage of low-tier drops removed by Fortune | Same | In game, earlier build; unit test |
| Bag item | Extra tooltip line when GTNH's coremod (`dreamcraft`) is installed | Missing | Not ported |
| Bag item | Applying Fortune to a bag in an anvil | Untested | Code only |
| Bag item | Creative tab with each group's bag and Fortune III bag | Same | In game, earlier build |
| Opening | Weighted picks, `MinItems` / `MaxItems` | Same | In game, earlier build; unit test |
| Opening | Random amounts | Same | In game, earlier build; unit test |
| Opening | Item groups drop together | Same | Unit test |
| Opening | Large amounts split into full stacks | Untested | Code only |
| Opening | Trash group mixed into a group's loot | Same | In game, earlier build; unit test |
| Opening | Fortune I and II reduce trash, Fortune III removes it | Same | In game, earlier build (III); unit test |
| Opening | `AllowFortuneBags=false` behaviour | Same | Unit test |
| Opening | Per-player drop limits, kept across restarts | Same | In game, earlier build |
| Opening | Drop counter file `LootBags.dat` | Differs | Plain text; a 1.7.10 world's counts are not read |
| Opening | Drops at the player with no pickup delay; one bag used, creative keeps it | Same | In game, earlier build |
| Opening | Opening sound at volume 0.75 | Untested | Code only (tests ran muted) |
| Opening | Damaged-bag message | Same | In game, earlier build |
| Opening | "Try again" message when nothing can drop | Untested | Code only |
| Loot list screen | Opens when a creative player sneak-uses a bag | Same | In game, earlier build |
| Loot list screen | 12x9 loot grid, background art and player inventory | Same | In game, earlier build |
| Loot list screen | Listed loot cannot be taken | Untested | Code only |
| Loot list screen | Held bag's slot is locked | Untested | Code only |
| Loot list screen | Drop information tooltip | Same | In game, earlier build |
| Config | `LootBags.xml` read and written in the original format | Same | In game, earlier build; unit test |
| Config | Sample config written when none exists | Same | In game, earlier build |
| Config | Duplicate groups or invalid NBT refuse the file | Same | Unit test |
| Config | A missing item refuses the file | Same | Unit test |
| Config | An empty group gets a cookie | Same | Unit test |
| Config | Broken file: sample at start, old groups kept on reload | Untested | Code only |
| Config | Operators are told at log-in about a broken file | Untested | Code only |
| Config | `AllowFortuneBags` option file | Same | In game, earlier build; unit test |
| Config | 1.7.10 item names and NBT, GTNH's loot file | Differs | Translated to 26.3; other mods' items need a mapping or `SkipUnknownItems=true` |
| Network | Groups sent to a player on join | Same | In game, earlier build |
| Network | Reloaded groups sent to players | Same | In game, earlier build (single player) |
| Network | Dedicated server and multiplayer client | Untested | No run |
| Command | `/lootbags` and its alias `/lbag` | Same | In game, earlier build |
| Command | Operator in creative required; others refused | Differs | The refusal text differs |
| Command | Use from the server console | Untested | Code only |
| Command | Usage hint with no arguments | Untested | Code only |
| Command | `reload`, successful | Same | In game, earlier build |
| Command | `reload`, failed | Differs | Says "Reload failed"; the original says "Reload successful" in red |
| Command | `addloot` adds the held item | Same | In game, earlier build |
| Command | Item name and NBT written by `addloot` | Differs | Written as 26.3 ids and components |
| Command | `addinventory` | Untested | Code only |
| Command | `addgroup` | Same | In game, earlier build |
| Command | Bad flags and unknown group errors | Same | In game, earlier build |
| Command | Asks for a held item first | Untested | Code only |
| Recipe viewer | A LootBag page for each group (JEI in place of NEI) | Untested | Code only |
| Recipe viewer | Look up a bag's contents, or the bags that drop an item | Untested | Code only |
| Recipe viewer | Bag variants in the item list | Untested | Code only |
| Recipe viewer | Page layout: drops sorted by weight, nine per row, cycling item groups | Untested | Code only |
| Recipe viewer | "Also has loot from" heading | Differs | English only |
| Recipe viewer | Page follows the looked-up bag's Fortune level | Missing | Only the page without Fortune exists |
| Recipe viewer | Drop tooltip: amount and chances | Differs | English only; an item group shows its first drop's amount |
| Recipe viewer | Advanced tooltip lines (drop id, weight, group) | Differs | Id and weight lines are absent; group is always shown |
| Recipe viewer | Drop limit line with the player's count | Differs | Shows the limit only |
| Language | English | Same | In game, earlier build |
| Language | German, Polish and Chinese | Untested | Files shipped |
