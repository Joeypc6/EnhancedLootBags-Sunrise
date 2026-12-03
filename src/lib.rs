//! Enhanced LootBags (Namikon, GTNewHorizons; GPL-3.0) for Sunrise: loot bags whose groups come from a config file.
//! A port of the GTNH 1.7.10 mod (`eu.usrv.enhancedlootbags`), written against Sunrise's Hooks and Parts.
//!
//! - `bag`: the `enhancedlootbags:lootbag` item (`ItemLootBag`); its group is `LootGroup` in its custom data
//!   component, Java's metadata.
//! - `state`, `model`, `xml`: `LootGroupsHandler` and the `LootBags.xml` file in Java's own format.
//! - `legacy`, `items`, `snbt`: 1.7.10 item names and NBT in 26.3 terms.
//! - `menu`: the creative loot list (`ContainerLootBag`, `GuiLootBag`).
//! - `command`: `/lootbags` and `/lbag` (`LootBagCommand`).
//! - the `enhancedlootbags:sync` payload: the server's groups for the client (`LootBagClientSyncMessage`).

mod bag;
mod command;
mod commands_menu;
mod items;
mod jei;
mod legacy;
mod menu;
mod model;
mod snbt;
mod state;
mod xml;

use mod_api::*;
use std::sync::Arc;

/// `LootBagClientSyncMessage`'s channel.
const SYNC: &str = "enhancedlootbags:sync";
/// The creative tab (`ELBCreativeTab`, `data/enhancedlootbags/sunrise/creative_tab/elbtab.json`).
const TAB: &str = "enhancedlootbags:elbtab";

fn sync_id() -> PayloadId {
    PayloadId(SYNC.to_owned())
}

/// `sendClientUpdate(player)`: the groups without their drops, as XML.
fn send_groups(host: &mut dyn ServerHost, player: u128) {
    let Some(text) = state::server_copy() else { return };
    let Some(p) = host.player(player) else { return };
    let _ = p.send_payload(host, &sync_id(), PayloadBytes(text.into_bytes()));
}

/// `/lbag reload`: the file read again; if it took, every player gets the new groups.
pub(crate) fn reload_and_send(host: &mut dyn ServerHost) -> bool {
    let dir = host.config_dir().to_path_buf();
    let ok = state::reload(&dir, &mut |n| items::name_ok(&*host, n), &mut items::nbt_ok);
    if ok {
        let online: Vec<u128> = state::with(|s| s.online.iter().copied().collect()).unwrap_or_default();
        for p in online {
            send_groups(host, p);
        }
    } else {
        state::log("[LootBags] Reload of LootBag file failed. Not sending client update");
    }
    ok
}

/// The client's side of the sync channel (`processServerConfig`).
struct SyncHandler;

impl IPayloadHandler for SyncHandler {
    fn handle(&self, payload: PayloadBytes, cx: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let Ok(host) = cx.client_host() {
            bag::ensure_loaded(&*host);
        }
        state::apply_server_copy(&String::from_utf8_lossy(&payload.0));
        Ok(())
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        commands_menu::register_payload(r);
        let key = r.item_key(bag::BAG);
        r.item_part(key, bag::Bag);
        r.menu_part(menu::MENU, menu::LootBagMenu);
        if let Err(e) = r.register_menu_screen(menu::MENU, Arc::new(menu::screen)) {
            state::log(&format!("screens: {}: {e}", menu::MENU));
        }
        r.payload_handlers().registrar("1").play_to_client(sync_id(), Some(Arc::new(SyncHandler)));
    }

    /// `registerIcons` / `getIconFromDamage`: a bag's icon follows its group's `LootbagIcon`. The shipped item model is
    /// the generic bag; a resource pack selects on these two properties in `assets/enhancedlootbags/items/lootbag.json`
    /// (`"property": "enhancedlootbags:icon"`, `"when": "enhancedlootbags:stone_age"`, or `enhancedlootbags:group`
    /// with the group number).
    fn register_select_item_model_property(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterSelectItemModelPropertyEvent<'_>,
    ) {
        if let Ok(id) = Identifier::parse("enhancedlootbags:icon") {
            event.register(id, |_config: &Tag| {
                let case = |when: &Tag| match when {
                    Tag::String(s) => Ok(s.to_string_lossy()),
                    _ => Err("a LootbagIcon name (text) expected".to_owned()),
                };
                let eval = |_host: &dyn ClientHost, input: &ItemModelPropertyInput<'_>| {
                    let group = bag::group_of(input.stack);
                    state::with(|s| s.groups.get(group).and_then(|g| g.icon.clone())).flatten()
                };
                Ok((case, eval))
            });
        }
        if let Ok(id) = Identifier::parse("enhancedlootbags:group") {
            event.register(id, |_config: &Tag| {
                let case = |when: &Tag| match when {
                    Tag::Int(i) => Ok(*i),
                    Tag::Short(i) => Ok(i32::from(*i)),
                    Tag::Byte(i) => Ok(i32::from(*i)),
                    Tag::Long(i) => Ok(*i as i32),
                    Tag::Double(d) => Ok(f64::from_bits(*d) as i32),
                    _ => Err("a group number expected".to_owned()),
                };
                let eval = |_host: &dyn ClientHost, input: &ItemModelPropertyInput<'_>| Some(bag::group_of(input.stack));
                Ok((case, eval))
            });
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(commands_menu::command());
        event.commands.extend(command::commands());
    }

    fn server_starting(&self, host: &mut dyn ServerHost, _event: &mut ServerStartingEvent) {
        bag::ensure_loaded(&*host);
    }

    /// `onPlayerJoin`: the player gets the server's groups; an operator hears of a file that didn't load
    /// (`AdminLogonErrors`).
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        bag::ensure_loaded(&*host);
        let player = event.player;
        state::with(|s| s.online.insert(player));
        send_groups(host, player);
        let errors = state::with(|s| s.admin_errors.clone()).unwrap_or_default();
        let op = host
            .player(player)
            .and_then(|p| p.permission_level(&*host))
            .is_some_and(|l| l >= 2);
        if op {
            for e in errors {
                bag::tell(host, player, Text::literal(e), Some("red"));
            }
        }
    }

    fn client_player_logging_in(&self, host: &mut dyn ClientHost, _event: &mut ClientPlayerLoggingInEvent) {
        bag::ensure_loaded(&*host);
    }

    /// Discover the loot-bag plugin when built-in JEI builds its recipe index.
    #[subscribe]
    fn register_jei_plugins(&self, host: &mut dyn ClientHost, event: &mut ::jei::RegisterJeiPluginsEvent) {
        if let Some(plugin) = crate::jei::LootBagPlugin::new(host) {
            event.register(Arc::new(plugin));
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        let player = event.player;
        state::with(|s| s.online.remove(&player));
    }

    /// `getSubItems`: the tab lists a bag of every group.
    fn build_creative_mode_tab_contents(&self, host: HostSide, event: &mut BuildCreativeModeTabContentsEvent<'_>) {
        if event.tab != TAB {
            if event.tab.starts_with("enhancedlootbags") {
                state::log(&format!("creative tab {} is not {TAB}", event.tab));
            }
            return;
        }
        let h: &dyn Host = match &host {
            HostSide::Server(h) => &**h,
            HostSide::Client(h) => &**h,
        };
        for stack in bag::creative_stacks(h) {
            let _ = event.output.insert(CreativeTabPlacement::Last, stack, CreativeTabVisibility::Both);
        }
    }
}
