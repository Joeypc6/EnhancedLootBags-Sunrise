//! A drop's item stack in the game (`Drop.getItemStack`, `ItemDescriptor.getItemStackwNBT`): its name through
//! `legacy::resolve`, its tag through `legacy::components`.

use crate::legacy;
use crate::model::Drop;
use crate::state;
use mod_api::*;
use std::collections::HashMap;

pub fn item_exists(host: &dyn Host, id: &str) -> bool {
    Identifier::parse(id).ok().and_then(|i| host.item_key(&i)).is_some()
}

fn names() -> HashMap<String, String> {
    state::with(|s| s.names.clone()).unwrap_or_default()
}

/// `ItemDescriptor.fromString(name) != null`: the name resolves to an item the game has.
pub fn name_ok(host: &dyn Host, name: &str) -> bool {
    let names = names();
    legacy::resolve(name, &names, &|id| item_exists(host, id)).is_some()
}

/// Whether a drop's tag parses.
pub fn nbt_ok(nbt: &str) -> bool {
    legacy::components(nbt, &Compound::new()).is_ok()
}

/// `getItemStack(amount)`: the drop's stack of `amount` (any size: the caller splits it), or None when the item or
/// its tag can't be made.
pub fn stack(host: &dyn Host, drop: &Drop, amount: i32) -> Option<ItemStack> {
    let names = names();
    let r = legacy::resolve(drop.item_name(), &names, &|id| item_exists(host, id))?;
    let components = legacy::components(drop.nbt(), &r.components).ok()?;
    let mut nbt = Compound::new();
    nbt.insert(JavaString::from("id"), Tag::String(JavaString::from(r.id.as_str())));
    nbt.insert(JavaString::from("count"), Tag::Int(amount.max(1)));
    if !components.is_empty() {
        nbt.insert(JavaString::from("components"), Tag::Compound(components));
    }
    ItemStack::from_nbt(host, &nbt)
}

/// The item's stack size (`getMaxStackSize`).
pub fn max_stack(host: &dyn Host, stack: &ItemStack) -> u32 {
    host.max_stack_size(stack.item()).unwrap_or(64).max(1)
}

/// `stack` split into stacks of the item's size (`splitStack` while too big).
pub fn split(host: &dyn Host, stack: ItemStack, amount: u32) -> Vec<ItemStack> {
    let max = max_stack(host, &stack);
    let mut left = amount;
    let mut out = Vec::new();
    while left > 0 {
        let n = left.min(max);
        let mut s = stack.clone();
        if s.set_count(n).is_ok() {
            out.push(s);
        }
        left -= n;
    }
    out
}

/// The id the `addloot` command writes for a stack (`ItemDescriptor.fromStack`): its 26.3 id.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> Option<String> {
    stack.item().id(host).map(|i| i.to_string())
}

/// The tag the `addloot` command writes: the stack's component patch as SNBT (empty for none).
pub fn stack_tag(stack: &ItemStack) -> String {
    match stack.components() {
        Some(c) if !c.as_nbt().is_empty() => crate::snbt::write(&Tag::Compound(c.as_nbt().clone())),
        _ => String::new(),
    }
}
