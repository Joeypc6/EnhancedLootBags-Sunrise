---
navigation:
  title: "addloot"
  parent: index.md
  position: 10
  icon: enhancedlootbags:lootbag
level: 2
---
# addloot

**Usage:** `/lootbags addloot <group> [<amount> <chance> <limit> <random>]`

Adds the stack in your hand to a group as a new drop. Without the other numbers it drops one item, weight 100, no limit, no random amount.

- `amount`: 1 to 64.
- `chance`: the weight, 1 to 255.
- `limit`: how often one player can get it, 0 for no limit.
- `random`: 1 drops 1 to amount, 0 always amount.

Operators only, in creative mode. The file is saved at once.
