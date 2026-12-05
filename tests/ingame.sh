#!/bin/bash
# In-game test of Enhanced LootBags on Sunrise 54595dff31, through a running game's control socket (sunrise-ctl),
# with enhancedlootbags among the game's mods, in a NEW creative world.
# Usage: SUNRISE_CONTROL=<control file> CTL=<sunrise-ctl> INST=<instance folder> bash tests/ingame.sh [part]
#   SHOTS: screenshots folder (default target/ingame-shots). part: all (default), or one of setup bag limits gui cmd gtnh.
export MSYS_NO_PATHCONV=1
[ -n "$SUNRISE_CONTROL" ] || { echo "set SUNRISE_CONTROL" >&2; exit 2; }
[ -n "$INST" ] || { echo "set INST to the instance folder" >&2; exit 2; }
export SUNRISE_CONTROL
CTL=${CTL:-sunrise-ctl}
c() { "$CTL" --timeout 20 "$@"; }
SHOTS=${SHOTS:-target/ingame-shots}; mkdir -p "$SHOTS"
PART=${1:-all}
pass=0; fail=0
check() { if echo "$2" | grep -q -- "$3"; then pass=$((pass+1)); echo "PASS $1"; else fail=$((fail+1)); echo "FAIL $1: $(echo "$2" | tr '\n' ' ' | head -c 400)"; fi; }
nocheck() { if echo "$2" | grep -q -- "$3"; then fail=$((fail+1)); echo "FAIL $1: $(echo "$2" | tr '\n' ' ' | head -c 400)"; else pass=$((pass+1)); echo "PASS $1"; fi; }
shot() { c screenshot "$(cygpath -w "$SHOTS")\\$1.png" >/dev/null; echo "  shot $1"; }
cmd() { c command "$*" >/dev/null; c wait 2 >/dev/null; }
# How many of an item the player has (inventory JSON's counts).
count() { c inventory | python -c "import sys,json; print(json.load(sys.stdin).get('counts',{}).get('$1',0))" | tr -d '
'; }
seq0() { c events 0 2>/dev/null | python -c "import sys,json; d=json.load(sys.stdin); print(d.get('seq', d.get('next', 0)))" | tr -d '\r'; }
B=enhancedlootbags:lootbag

CFG="$INST/config/EnhancedLootBags"

part() { [ "$PART" = all ] || [ "$PART" = "$1" ]; }

if part setup; then
  echo "== setup (day, peaceful, healed, creative)"
  c wait-ready >/dev/null
  for k in "time set day" "gamerule advance_time false" "weather clear" "difficulty peaceful" "effect give @s minecraft:instant_health 1 10" "effect give @s minecraft:saturation 1000 10 true" "gamemode creative" "clear @s"; do cmd "$k"; done
  check "sample LootBags.xml written" "$(cat "$CFG/LootBags.xml" 2>&1)" 'GroupName="Sample Item group"'
  check "options file written" "$(cat "$CFG/enhancedlootbags.cfg" 2>&1)" "B:AllowFortuneBags=true"
  check "no panic in the log" "$(c logs 2>&1 | grep -ci panic)" "^0$"
fi

if part bag; then
  echo "== 1 the bag: names, tooltips, opening"
  cmd "give @s $B[custom_data={LootGroup:1}] 3"
  cmd "give @s $B 2"
  cmd "give @s $B[custom_data={LootGroup:99}] 1"
  inv=$(c inventory)
  check "bags given" "$inv" "$B"
  c select 1 >/dev/null
  c open-inventory >/dev/null; c wait 5 >/dev/null; shot 01-inventory; c close >/dev/null
  cmd "gamemode survival"
  before=$(count $B)
  c select 1 >/dev/null; c use-item >/dev/null; c wait 10 >/dev/null
  after=$(count $B)
  check "one bag used up" "$((before-after))" "^1$"
  got=$(( $(count minecraft:diamond) + $(count minecraft:cake) + $(count minecraft:charcoal) ))
  check "the sample group dropped (diamond, cake or charcoal)" "$got" "^[1-9]"
  c select 2 >/dev/null; c use-item >/dev/null; c wait 10 >/dev/null
  check "group 0 (trash) drops charcoal" "$(count minecraft:charcoal)" "^[1-9]"
  c select 3 >/dev/null; c use-item >/dev/null; c wait 10 >/dev/null
  check "an unknown group says it's damaged" "$(c messages)" "damaged"
  check "the damaged bag is kept" "$(count $B)" "^4$"
  shot 02-after-opening
  cmd "gamemode creative"
  cmd "clear @s"
  cmd "give @s $B[custom_data={LootGroup:1}] 1"
  c select 1 >/dev/null; c use-item >/dev/null; c wait 10 >/dev/null
  check "a creative player keeps the bag" "$(count $B)" "^1$"
fi

if part limits; then
  echo "== 2 Fortune III and the per-player limit (diamond: 5)"
  cmd "gamemode survival"
  cmd "clear @s"
  cmd "give @s $B[custom_data={LootGroup:1},minecraft:enchantments={\"minecraft:fortune\":3}] 30"
  c select 1 >/dev/null
  for i in $(seq 1 30); do c use-item >/dev/null; c wait 3 >/dev/null; done
  c wait 10 >/dev/null
  check "Fortune III drops no trash (no charcoal)" "$(count minecraft:charcoal)" "^0$"
  d=$(count minecraft:diamond)
  check "the diamond stops at its limit of 5 (got $d)" "$d" "^[0-5]$"
  check "cakes fill the rest" "$(count minecraft:cake)" "^[1-9]"
  dat=$(cat "$INST"/saves/*/enhancedlootbags/LootBags.dat 2>/dev/null)
  # Earlier parts may have dropped a diamond too: the saved count is what the player got in all, at most 5.
  check "the limit is saved per world" "$dat" "_1_sample_Loot_DiamondDrop=[1-5]$"
  check "the diamond keeps its lore" "$(c inventory)" "shiny"
  cmd "gamemode creative"
fi

if part gui; then
  echo "== 3 creative + sneak: the loot list"
  cmd "clear @s"
  cmd "give @s $B[custom_data={LootGroup:1}] 1"
  c select 1 >/dev/null
  c key shift down >/dev/null; c wait 3 >/dev/null; c use-item >/dev/null; c wait 5 >/dev/null; c key shift up >/dev/null
  c wait 10 >/dev/null
  scr=$(c screen)
  check "the loot list opened" "$scr" "lootbag"
  check "the bag wasn't used" "$(count $B)" "^1$"
  shot 03-loot-list
  # Hover the first loot cell for its tooltip (12,8 in the 238x256 window).
  c ui > "$SHOTS/03-ui.json"
  c close >/dev/null
fi

if part cmd; then
  echo "== 4 /lootbags (/lbag)"
  cmd "gamemode creative"
  cmd "clear @s"
  cmd "item replace entity @p weapon.mainhand with minecraft:stone"
  c command "lbag addgroup 7" >/dev/null; c wait 3 >/dev/null
  check "addgroup" "$(c messages)" "New group added (ID: 7"
  c command "lbag addloot 7" >/dev/null; c wait 3 >/dev/null
  check "addloot" "$(c messages)" "Item minecraft:stone added to LootGroup ID 7"
  check "saved to LootBags.xml" "$(cat "$CFG/LootBags.xml")" 'ItemName="minecraft:stone"'
  c command "lbag addloot 99" >/dev/null; c wait 3 >/dev/null
  check "unknown group" "$(c messages)" "LootGroup ID 99 is unknown"
  c command "lootbags addloot 7 65 1 0 0" >/dev/null; c wait 3 >/dev/null
  check "bad flags" "$(c messages)" "Some flags are wrong"
  c command "lbag reload" >/dev/null; c wait 3 >/dev/null
  check "reload" "$(c messages)" "Reload successful"
  cmd "give @s $B[custom_data={LootGroup:7}] 1"
  c select 1 >/dev/null; c use-item >/dev/null; c wait 5 >/dev/null
  check "the new group gives stone (creative)" "$(count minecraft:stone)" "^[1-9]"
  cmd "gamemode survival"
  c command "lbag reload" >/dev/null; c wait 3 >/dev/null
  check "not in creative: refused" "$(c messages)" "permission"
  cmd "gamemode creative"
fi

if part gtnh; then
  echo "== 5 GTNH's LootBags.xml (SkipUnknownItems on)"
  cp "$CFG/LootBags.xml" "$SHOTS/LootBags.sample.xml"
  cp "$GTNH_XML" "$CFG/LootBags.xml"
  sed -i 's/B:SkipUnknownItems=false/B:SkipUnknownItems=true/' "$CFG/enhancedlootbags.cfg"
  c command "lbag reload" >/dev/null; c wait 5 >/dev/null
  check "GTNH's file loads" "$(c messages)" "Reload successful"
  cmd "clear @s"
  cmd "give @s $B[custom_data={LootGroup:1}] 5"
  cmd "give @s $B[custom_data={LootGroup:28}] 5"
  c open-inventory >/dev/null; c wait 5 >/dev/null; shot 05-gtnh-bags; c close >/dev/null
  cmd "gamemode survival"
  c select 1 >/dev/null
  for i in 1 2 3 4 5; do c use-item >/dev/null; c wait 3 >/dev/null; done
  c select 2 >/dev/null
  for i in 1 2 3 4 5; do c use-item >/dev/null; c wait 3 >/dev/null; done
  c wait 10 >/dev/null
  check "GTNH bags opened" "$(count $B)" "^0$"
  c inventory > "$SHOTS/05-gtnh-inventory.json"
  shot 05-gtnh-loot
  cp "$SHOTS/LootBags.sample.xml" "$CFG/LootBags.xml"
  sed -i 's/B:SkipUnknownItems=true/B:SkipUnknownItems=false/' "$CFG/enhancedlootbags.cfg"
  cmd "gamemode creative"
  c command "lbag reload" >/dev/null; c wait 3 >/dev/null
  check "the sample file is back" "$(c messages)" "Reload successful"
fi

echo "== done: $pass passed, $fail failed"
check "no panic in the log (end)" "$(c logs 2>&1 | grep -ci panic)" "^0$"
[ "$fail" = 0 ]
