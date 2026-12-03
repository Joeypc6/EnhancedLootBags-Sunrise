//! Loot group recipes and bag subtypes for Sunrise's built-in JEI.

use crate::model::{self, Drop, LootGroup, LootGroups};
use crate::{bag, items, state};
use ::jei::api::*;
use mod_api::text::TextStyle;
use mod_api::*;
use std::sync::Arc;

const CATEGORY: &str = "enhancedlootbags:lootbag";
const BACKGROUND: &str = "enhancedlootbags:gui/nei";

pub(crate) struct LootBagPlugin {
    groups: LootGroups,
    icon: Option<ItemStack>,
    extras: Vec<ItemStack>,
}

impl LootBagPlugin {
    pub(crate) fn new(host: &dyn ClientHost) -> Option<Self> {
        bag::ensure_loaded(host);
        let (groups, ids) = state::with(|s| {
            (
                s.groups.clone(),
                s.client_groups
                    .groups
                    .iter()
                    .map(|g| g.id)
                    .collect::<Vec<_>>(),
            )
        })?;
        Some(Self {
            groups,
            icon: bag::bag_stack(host, 0, 0),
            extras: ids
                .into_iter()
                .filter(|&id| id != 0)
                .filter_map(|id| bag::bag_stack(host, id, 0))
                .collect(),
        })
    }
}

impl JeiPlugin for LootBagPlugin {
    fn plugin_uid(&self) -> String {
        "enhancedlootbags:jei_plugin".into()
    }

    fn register_item_subtypes(&self, registration: &mut SubtypeRegistration<'_>) {
        registration.register_item_subtype(bag::BAG, Arc::new(BagSubtype));
    }

    fn register_extra_ingredients(&self, registration: &mut ExtraIngredientRegistration) {
        registration.add_extra_item_stacks(self.extras.iter().cloned());
    }

    fn register_categories(&self, registration: &mut CategoryRegistration) {
        let rows = self
            .groups
            .groups
            .iter()
            .map(|group| model::drop_groups(group).len().div_ceil(9))
            .max()
            .unwrap_or(0)
            .max(1);
        registration.add_category(Arc::new(LootBagCategory {
            height: 38 + 18 * rows as i32,
            icon: self.icon.clone(),
        }));
    }

    fn register_recipes(&self, host: &dyn ClientHost, registration: &mut RecipeRegistration) {
        for group in &self.groups.groups {
            let Some(bag) = bag::bag_stack(host, group.id, 0) else {
                continue;
            };
            let mut drop_groups = model::drop_groups(group);
            drop_groups.sort_by_key(|g| -g.iter().map(|d| d.chance).sum::<i32>());
            let drops = drop_groups
                .iter()
                .map(|group_drops| {
                    let mut stacks = Vec::new();
                    let mut tooltip = Vec::new();
                    for drop in group_drops {
                        if let Some(stack) = items::stack(host, drop, drop.amount) {
                            stacks.push(stack);
                        } else {
                            let fire = Identifier::parse("minecraft:fire")
                                .ok()
                                .and_then(|id| host.item_key(&id))
                                .and_then(|key| ItemStack::new(key, 1));
                            stacks.extend(fire);
                            tooltip.push(Text::literal(format!(
                                "no entries found for item name \"{}\"",
                                drop.item_name()
                            )));
                        }
                    }
                    if let Some(first) = group_drops.first() {
                        tooltip.extend(lines(&self.groups, group, first, group_drops));
                    }
                    (stacks, tooltip)
                })
                .collect();
            let trash = group
                .combine_with_trash
                .then(|| self.groups.get(group.trash_group))
                .flatten()
                .map(|group| Text::translate(group.name(), Vec::new()));
            registration.add_recipe_with_id(
                RecipeTypeId::new(CATEGORY),
                format!("enhancedlootbags:group_{}", group.id),
                LootBagRecipe { bag, drops, trash },
            );
        }
    }
}

struct BagSubtype;

impl SubtypeInterpreter for BagSubtype {
    fn subtype_uid(&self, ingredient: &TypedIngredient, _context: UidContext) -> Option<String> {
        match ingredient {
            TypedIngredient::Item(stack) => Some(bag::group_of(stack).to_string()),
            _ => None,
        }
    }
}

struct LootBagRecipe {
    bag: ItemStack,
    drops: Vec<(Vec<ItemStack>, Vec<Text>)>,
    trash: Option<Text>,
}

struct LootBagCategory {
    height: i32,
    icon: Option<ItemStack>,
}

impl RecipeCategory for LootBagCategory {
    fn recipe_type(&self) -> RecipeTypeId {
        RecipeTypeId::new(CATEGORY)
    }
    fn title(&self) -> Text {
        Text::translate("enhancedlootbags.nei.category", Vec::new())
    }
    fn width(&self) -> i32 {
        166
    }
    fn height(&self) -> i32 {
        self.height
    }
    fn needs_recipe_border(&self) -> bool {
        false
    }

    fn icon(&self) -> Option<CategoryIcon> {
        self.icon
            .clone()
            .map(|stack| CategoryIcon::Ingredient(TypedIngredient::Item(stack)))
    }

    fn set_recipe(
        &self,
        builder: &mut RecipeLayoutBuilder,
        recipe: &RegisteredRecipe,
        _focuses: &FocusGroup,
    ) {
        let Some(recipe) = recipe.downcast_ref::<LootBagRecipe>() else {
            return;
        };
        builder
            .add_input_slot(3, 4)
            .set_background(false)
            .add_item_stack(recipe.bag.clone());
        for (i, (stacks, tooltip)) in recipe.drops.iter().enumerate() {
            let slot = builder.add_output_slot(3 + 18 * (i % 9) as i32, 33 + 18 * (i / 9) as i32);
            slot.set_background(false)
                .add_item_stacks(stacks.iter().cloned());
            for line in tooltip {
                slot.add_tooltip_line(line.clone());
            }
        }
    }

    fn draw(
        &self,
        recipe: &RegisteredRecipe,
        _slots: &[RecipeSlot],
        draw: &mut dyn DrawContext,
        [x, y]: [f32; 2],
        _mouse: [f32; 2],
        _gui_ticks: i32,
    ) {
        let Some(recipe) = recipe.downcast_ref::<LootBagRecipe>() else {
            return;
        };
        draw.sprite(
            BACKGROUND,
            [7.0, 14.0, 162.0, 47.0],
            [x + 2.0, y + 3.0, 162.0, 47.0],
            None,
        );
        for row in 1..recipe.drops.len().div_ceil(9) {
            draw.sprite(
                BACKGROUND,
                [7.0, 43.0, 162.0, 18.0],
                [x + 2.0, y + 32.0 + 18.0 * row as f32, 162.0, 18.0],
                None,
            );
        }
        if let Some(trash) = &recipe.trash {
            draw.text(
                "Also has loot from:",
                [x + 24.0, y + 4.0],
                0xFF00_0000,
                false,
            );
            let font = Identifier::parse("minecraft:default").expect("valid font identifier");
            let _ = draw.text_with_font(&font, trash, [x + 24.0, y + 13.0], 0xFF00_0000, false);
        }
    }
}

/// `DecimalFormat("##0.##")`.
fn chance(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// `addTooltip` for one drop of a drop group (no advanced lines: those need the F3+H state per frame).
fn lines(groups: &LootGroups, group: &LootGroup, drop: &Drop, drop_group: &[&Drop]) -> Vec<Text> {
    let mut out = Vec::new();
    if drop.random_amount {
        out.push(Text::literal(format!("Amount: 1-{} (random)", drop.amount)));
    } else {
        out.push(Text::literal(format!("Amount: {}", drop.amount)));
    }
    let pct = |f: i32| {
        chance(
            drop_group
                .iter()
                .map(|d| model::percentage(groups, group, d.chance, f))
                .sum(),
        )
    };
    let mut underlined = TextStyle::default();
    underlined.underlined = Some(true);
    out.push(
        Text::literal("Drop % (F0/1/2/3): ")
            .append(Text::literal(pct(0)).with_style(underlined))
            .append(Text::literal(format!(
                " | {} | {} | {}",
                pct(1),
                pct(2),
                pct(3)
            ))),
    );
    if drop.limited_drop_count > 0 {
        out.push(Text::literal(format!(
            "Drop limit: {}",
            drop.limited_drop_count
        )));
    }
    if !drop.item_group().is_empty() {
        out.push(Text::literal(format!("Drop group: {}", drop.item_group())));
    }
    out
}
