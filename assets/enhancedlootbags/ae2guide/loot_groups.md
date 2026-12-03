# Loot Groups

The groups live in `config/EnhancedLootBags/LootBags.xml`, in the same format as the Java mod's, so a pack's file (GT: New Horizons' one included) can be copied in as it is. With no file, a sample with two groups is written.

```xml
<LootGroups>
    <LootGroup GroupMetaID="1" GroupName="Sample Item group" Rarity="0" MinItems="1" MaxItems="1" CombineTrashGroup="true" TrashGroup="0">
        <Loot Identifier="sample_Loot_DiamondDrop" ItemName="minecraft:diamond" Amount="1" NBTTag="{display:{Lore:[&quot;Oh, shiny&quot;]}}" Chance="100" ItemGroup="" LimitedDropCount="5" RandomAmount="false"/>
    </LootGroup>
</LootGroups>
```

**A group:** `GroupMetaID` (the bag's group, unique: never change it once used), `GroupName` (text or a lang key), `Rarity` (0 common to 3 epic), `MinItems`/`MaxItems` (one opening gives MinItems, or with a larger MaxItems 1 to MaxItems), `CombineTrashGroup` and `TrashGroup` (the group mixed in), and an optional `LootbagIcon`.

**A drop:** `Identifier` (unique, keys the per-player limit), `ItemName` (`modid:name` or `modid:name:meta` as 1.7.10 wrote it, or a 26.3 id), `Amount`, `NBTTag` (1.7.10 NBT or a 26.3 component patch), `Chance` (a weight), `ItemGroup` (drops of one item group always drop together), `LimitedDropCount` (0: no limit) and `RandomAmount` (1 to Amount).

1.7.10 vanilla names and tags are translated to 26.3 (dyes, wool, fish, potions, spawn eggs, names, lore, enchantments). Other mods' names can be mapped in `config/EnhancedLootBags/ItemNames.txt`, one `Old:name:meta = new:id` per line. A file naming an item the game doesn't have is refused, as in Java, and the sample is used; `B:SkipUnknownItems=true` in `enhancedlootbags.cfg` leaves such drops out instead. `B:AllowFortuneBags=false` keeps the trash in Fortune III bags.

In GTNH's quests a bag is `enhancedlootbags:lootbag` with its group as the damage value; here the same bag is `enhancedlootbags:lootbag` with that number as `LootGroup` in its custom data:

`/give @s enhancedlootbags:lootbag[custom_data={LootGroup:1}]`

Operators change groups in game with `/lootbags` (see the commands menu, `/enhancedlootbags`).
