# Changelog

## 1.3.5-alpha.1 (first Sunrise release)

A port of Enhanced LootBags 1.3.5 (GTNewHorizons) to Sunrise (Minecraft Java 26.3), built for Sunrise Dev 814d486.
An early version: see `PARITY.md` for what has been tested and how it differs from the original.

- The loot bag `enhancedlootbags:lootbag`, one per loot group (`LootGroup` in its custom data), named and coloured by its group.
- `config/EnhancedLootBags/LootBags.xml` in the original's format; trash groups, Fortune bags, item groups, random amounts and per-player drop limits.
- 1.7.10 item names and NBT translated to 26.3; other mods' names mapped in `ItemNames.txt`.
- The creative loot list with drop chances, `/lootbags` (`/lbag`), the creative tab, and a JEI page.
- W guide pages (English, German, Spanish) and the `/enhancedlootbags` commands menu with GuideME.
