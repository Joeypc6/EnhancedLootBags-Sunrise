# Grupos de botín

Los grupos están en `config/EnhancedLootBags/LootBags.xml`, con el mismo formato que el mod de Java, así que el archivo de un modpack (también el de GT: New Horizons) se puede copiar tal cual. Si no existe, se escribe un ejemplo con dos grupos.

**Un grupo:** `GroupMetaID` (el grupo de la bolsa, único: no lo cambies una vez usado), `GroupName` (texto o una clave de idioma), `Rarity` (0 común a 3 épico), `MinItems`/`MaxItems` (una apertura da MinItems, o con un MaxItems mayor de 1 a MaxItems), `CombineTrashGroup` y `TrashGroup` (el grupo que se mezcla) y un `LootbagIcon` opcional.

**Un botín:** `Identifier` (único, clave del límite por jugador), `ItemName` (`modid:name` o `modid:name:meta` como en 1.7.10, o una id de 26.3), `Amount`, `NBTTag` (NBT de 1.7.10 o un parche de componentes de 26.3), `Chance` (un peso), `ItemGroup` (el botín de un mismo grupo sale siempre junto), `LimitedDropCount` (0: sin límite) y `RandomAmount` (de 1 a Amount).

Los nombres y etiquetas vanilla de 1.7.10 se traducen a 26.3. Los nombres de otros mods se asignan en `config/EnhancedLootBags/ItemNames.txt`, una línea `Viejo:name:meta = nuevo:id`. Un archivo con objetos que el juego no tiene se rechaza, como en Java; `B:SkipUnknownItems=true` en `enhancedlootbags.cfg` omite ese botín en su lugar. `B:AllowFortuneBags=false` deja la basura también en las bolsas con Fortuna III.

En las misiones de GTNH una bolsa es `enhancedlootbags:lootbag` con el grupo como valor de daño; aquí es `enhancedlootbags:lootbag` con ese número como `LootGroup` en sus datos personalizados:

`/give @s enhancedlootbags:lootbag[custom_data={LootGroup:1}]`

Los operadores cambian los grupos en el juego con `/lootbags` (mira el menú de comandos, `/enhancedlootbags`).
