# Beutegruppen

Die Gruppen stehen in `config/EnhancedLootBags/LootBags.xml`, im selben Format wie beim Java-Mod, sodass die Datei eines Modpacks (auch die von GT: New Horizons) unverändert übernommen werden kann. Fehlt die Datei, wird ein Beispiel mit zwei Gruppen geschrieben.

**Eine Gruppe:** `GroupMetaID` (die Gruppe des Sacks, eindeutig: nach Gebrauch nie ändern), `GroupName` (Text oder ein Sprachschlüssel), `Rarity` (0 gewöhnlich bis 3 episch), `MinItems`/`MaxItems` (ein Öffnen gibt MinItems, oder bei größerem MaxItems 1 bis MaxItems), `CombineTrashGroup` und `TrashGroup` (die beigemischte Gruppe) und ein optionales `LootbagIcon`.

**Eine Beute:** `Identifier` (eindeutig, Schlüssel der Spielergrenze), `ItemName` (`modid:name` oder `modid:name:meta` wie in 1.7.10, oder eine 26.3-ID), `Amount`, `NBTTag` (1.7.10-NBT oder ein 26.3-Komponenten-Patch), `Chance` (ein Gewicht), `ItemGroup` (Beute derselben Gruppe fällt immer zusammen), `LimitedDropCount` (0: keine Grenze) und `RandomAmount` (1 bis Amount).

1.7.10-Namen und -Tags von Vanilla werden nach 26.3 übersetzt. Namen anderer Mods lassen sich in `config/EnhancedLootBags/ItemNames.txt` zuordnen, eine Zeile `Alt:name:meta = neu:id`. Eine Datei mit Gegenständen, die das Spiel nicht hat, wird wie in Java abgelehnt; `B:SkipUnknownItems=true` in `enhancedlootbags.cfg` lässt solche Beute stattdessen weg. `B:AllowFortuneBags=false` lässt den Müll auch in Säcken mit Glück III.

In den Quests von GTNH ist ein Sack `enhancedlootbags:lootbag` mit der Gruppe als Schadenswert; hier ist es `enhancedlootbags:lootbag` mit dieser Zahl als `LootGroup` in seinen Custom Data:

`/give @s enhancedlootbags:lootbag[custom_data={LootGroup:1}]`

Operatoren ändern Gruppen im Spiel mit `/lootbags` (siehe das Befehlsmenü, `/enhancedlootbags`).
