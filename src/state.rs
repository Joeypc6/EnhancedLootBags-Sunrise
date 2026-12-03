//! `LootGroupsHandler`'s state and its file handling: the groups from `config/EnhancedLootBags/LootBags.xml` (both
//! sides load the file, as Java's `PreInit` does), the client's copy the server sends, the merged groups' cache, the
//! options (`EnhancedLootBags.cfg`), the pack's item-name map and the per-world drop counter (`LootBags.dat`).
//!
//! One mod instance serves the client and the integrated server, as Java's static handler did, so the state is one
//! static behind a lock.

use crate::model::{self, LootGroups, Problem, XorShift};
use crate::xml;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const MODID: &str = "enhancedlootbags";
/// `NICEFOLDERNAME`: the config folder's name.
pub const FOLDER: &str = "EnhancedLootBags";

/// `ELBConfig`.
#[derive(Debug, Clone)]
pub struct Options {
    /// `AllowFortuneBags`: a Fortune III bag drops no trash.
    pub allow_fortune_bags: bool,
    /// This port's: a drop whose item the game doesn't have is left out instead of refusing the whole file.
    pub skip_unknown_items: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { allow_fortune_bags: true, skip_unknown_items: false }
    }
}

pub struct State {
    pub loaded: bool,
    pub config_dir: PathBuf,
    pub options: Options,
    /// `_mLootGroups`: this side's own file.
    pub groups: LootGroups,
    /// `_mClientSideLootGroups`: the copy the server sent (the local file's until then).
    pub client_groups: LootGroups,
    /// The pack's item-name map (`ItemNames.txt`).
    pub names: HashMap<String, String>,
    /// Problems of the last load, for the operators' log-in message (`AdminLogonErrors`).
    pub admin_errors: Vec<String>,
    pub rng: XorShift,
    /// The drop counter's world folder and values (`uuid_group_drop` -> count), loaded on first use per world.
    pub counter_world: Option<PathBuf>,
    pub counter: HashMap<String, i32>,
    /// Players on the server, for sending a reloaded file to everyone.
    pub online: HashSet<u128>,
}

pub static STATE: Mutex<Option<State>> = Mutex::new(None);

pub fn with<T>(f: impl FnOnce(&mut State) -> T) -> Option<T> {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    g.as_mut().map(f)
}

pub fn log(msg: &str) {
    eprintln!("[{MODID}] {msg}");
}

fn config_file(dir: &Path) -> PathBuf {
    dir.join(FOLDER).join("LootBags.xml")
}

/// `ELBConfig`'s file, in Forge's config syntax as the Java mod wrote it (`B:AllowFortuneBags=true` in `generic {}`).
const OPTIONS_DEFAULT: &str = "# Configuration file\n\ngeneric {\n    # Set to true to disable the TrashGroup merging if FortuneIII is applied to a lootbag [default: true]\n    B:AllowFortuneBags=true\n\n    # Sunrise port only: leave out drops whose item the game doesn't have instead of refusing the whole LootBags.xml [default: false]\n    B:SkipUnknownItems=false\n}\n\n";

pub fn parse_options(text: &str) -> Options {
    let mut o = Options::default();
    for line in text.lines() {
        let l = line.trim();
        let Some((k, v)) = l.split_once('=') else { continue };
        let k = k.trim().trim_start_matches("B:");
        let v = v.trim().eq_ignore_ascii_case("true");
        match k {
            "AllowFortuneBags" => o.allow_fortune_bags = v,
            "SkipUnknownItems" => o.skip_unknown_items = v,
            _ => {}
        }
    }
    o
}

fn read_options(dir: &Path) -> Options {
    let path = dir.join(FOLDER).join(format!("{MODID}.cfg"));
    match std::fs::read_to_string(&path) {
        Ok(t) => parse_options(&t),
        Err(_) => {
            let _ = std::fs::create_dir_all(dir.join(FOLDER));
            let _ = std::fs::write(&path, OPTIONS_DEFAULT);
            Options::default()
        }
    }
}

const NAMES_DEFAULT: &str = "# Enhanced LootBags for Sunrise: item names for LootBags.xml.\n# LootBags.xml names items as 1.7.10 did (modid:name or modid:name:meta). Vanilla names are translated to 26.3\n# by the mod itself; map any other name to a 26.3 item id here, one per line:\n#   Forestry:apiaristHelmet = forestry:apiarist_helmet\n#   gregtech:gt.metaitem.01:11305 = gtceu:steel_ingot\n# A name with its meta is looked up first, then without.\n";

fn read_names(dir: &Path) -> HashMap<String, String> {
    let path = dir.join(FOLDER).join("ItemNames.txt");
    match std::fs::read_to_string(&path) {
        Ok(t) => crate::legacy::parse_name_map(&t),
        Err(_) => {
            let _ = std::fs::create_dir_all(dir.join(FOLDER));
            let _ = std::fs::write(&path, NAMES_DEFAULT);
            HashMap::new()
        }
    }
}

/// `SaveLootGroups`.
pub fn save(dir: &Path, groups: &LootGroups) -> bool {
    let path = config_file(dir);
    let _ = std::fs::create_dir_all(dir.join(FOLDER));
    match std::fs::write(&path, xml::write_groups(groups)) {
        Ok(()) => true,
        Err(e) => {
            log(&format!("[LootBags] Unable to create new LootBags.xml. Is the config directory write protected? ({e})"));
            false
        }
    }
}

/// Reads and checks a file's text. `local` checks the items as well (`VerifyConfig`).
pub fn load_text(
    text: &str,
    local: bool,
    options: &Options,
    item_ok: &mut dyn FnMut(&str) -> bool,
    nbt_ok: &mut dyn FnMut(&str) -> bool,
) -> Result<(LootGroups, Vec<Problem>), Vec<Problem>> {
    let mut groups = xml::read_groups(text).map_err(|e| vec![Problem { message: format!("[LootBags] {e}"), fatal: true }])?;
    let problems = model::verify(&mut groups, local, options.skip_unknown_items, item_ok, nbt_ok);
    if problems.iter().any(|p| p.fatal) {
        return Err(problems);
    }
    Ok((groups, problems))
}

/// `LoadConfig` / `reload`: (re)reads the file. A missing file gets the sample; a broken one keeps the groups as they
/// were (the sample on first load) and says why. Returns whether the file was taken.
pub fn reload(
    config_dir: &Path,
    item_ok: &mut dyn FnMut(&str) -> bool,
    nbt_ok: &mut dyn FnMut(&str) -> bool,
) -> bool {
    let first = with(|s| !s.loaded).unwrap_or(true);
    let options = read_options(config_dir);
    let names = read_names(config_dir);
    if first {
        // The name map is needed by the item checks below.
        let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if g.is_none() {
            *g = Some(State {
                loaded: false,
                config_dir: config_dir.to_path_buf(),
                options: options.clone(),
                groups: LootGroups::default(),
                client_groups: LootGroups::default(),
                names: names.clone(),
                admin_errors: Vec::new(),
                rng: XorShift::from_clock(),
                counter_world: None,
                counter: HashMap::new(),
                online: HashSet::new(),
            });
        }
    }
    with(|s| {
        s.options = options.clone();
        s.names = names.clone();
    });
    let path = config_file(config_dir);
    if !path.exists() {
        save(config_dir, &model::sample_config());
    }
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let result = load_text(&text, true, &options, item_ok, nbt_ok);
    let (taken, problems) = match result {
        Ok((groups, problems)) => {
            with(|s| {
                s.client_groups = groups.clone();
                s.groups = groups;
            });
            (true, problems)
        }
        Err(problems) => {
            log("[LootBags] New config will NOT be activated. Please check your error-log and try again");
            if first {
                log("[LootBags] Configuration File seems to be damaged, nothing will be loaded!");
                let sample = model::sample_config();
                with(|s| {
                    s.client_groups = sample.clone();
                    s.groups = sample;
                });
            }
            (false, problems)
        }
    };
    for p in &problems {
        log(&p.message);
    }
    with(|s| {
        s.loaded = true;
        if first && !taken {
            s.admin_errors.push("[LootBags] Config file not loaded due errors".into());
        }
    });
    taken
}

/// `processServerConfig`: the server's groups (no drops) replace the client's copy.
pub fn apply_server_copy(text: &str) -> bool {
    let options = with(|s| s.options.clone()).unwrap_or_default();
    match load_text(text, false, &options, &mut |_| true, &mut |_| true) {
        Ok((groups, _)) => {
            with(|s| s.client_groups = groups);
            log("[LootBags] Received and activated configuration from server");
            true
        }
        Err(_) => {
            log("[LootBags] Received invalid configuration from server; Not activated!");
            false
        }
    }
}

/// `getClientSideXMLStream`.
pub fn server_copy() -> Option<String> {
    with(|s| xml::write_groups(&s.groups.reduced()))
}

// ---- The drop counter (`PersistedDataBase("LootBags.dat")`), one file per world.

fn counter_path(world: &Path) -> PathBuf {
    world.join(MODID).join("LootBags.dat")
}

fn load_counter(world: &Path) -> HashMap<String, i32> {
    std::fs::read_to_string(counter_path(world))
        .map(|t| {
            t.lines()
                .filter_map(|l| {
                    let (k, v) = l.rsplit_once('=')?;
                    Some((k.to_owned(), v.trim().parse().ok()?))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_counter(world: &Path, counter: &HashMap<String, i32>) {
    let mut keys: Vec<&String> = counter.keys().collect();
    keys.sort();
    let mut text = String::from("# Enhanced LootBags: how often each player got each limited drop (uuid_group_drop=count)\n");
    for k in keys {
        text.push_str(&format!("{k}={}\n", counter[k]));
    }
    let path = counter_path(world);
    let _ = std::fs::create_dir_all(path.parent().unwrap_or(world));
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// Makes the counter the world's (`InitStorage`).
pub fn counter_for(s: &mut State, world: &Path) {
    if s.counter_world.as_deref() != Some(world) {
        s.counter = load_counter(world);
        s.counter_world = Some(world.to_path_buf());
    }
}

/// `getDropCount`.
pub fn drop_count(s: &State, key: &str) -> i32 {
    s.counter.get(key).copied().unwrap_or(0)
}

/// `setValue(uid, count)`, saved at once as yamcore's database did.
pub fn set_drop_count(s: &mut State, key: &str, count: i32) {
    s.counter.insert(key.to_owned(), count);
    if let Some(world) = s.counter_world.clone() {
        save_counter(&world, &s.counter);
    }
}

/// `getUniqueLootIdentifier`: `uuid_group_drop`.
pub fn loot_key(player: u128, group: i32, drop: &str) -> String {
    format!("{}_{group}_{drop}", uuid_string(player))
}

/// `UUID.toString()`.
pub fn uuid_string(u: u128) -> String {
    let h = format!("{u:032x}");
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let o = parse_options(OPTIONS_DEFAULT);
        assert!(o.allow_fortune_bags && !o.skip_unknown_items);
        let o = parse_options("generic {\n B:AllowFortuneBags=false\n B:SkipUnknownItems=true\n}");
        assert!(!o.allow_fortune_bags && o.skip_unknown_items);
    }

    #[test]
    fn uuids() {
        assert_eq!(uuid_string(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef), "01234567-89ab-cdef-0123-456789abcdef");
        assert_eq!(loot_key(1, 5, "x"), "00000000-0000-0000-0000-000000000001_5_x");
    }

    #[test]
    fn counter_file() {
        let dir = std::env::temp_dir().join(format!("elb-test-{}", std::process::id()));
        let mut m = HashMap::new();
        m.insert("a_1_b".to_owned(), 3);
        save_counter(&dir, &m);
        assert_eq!(load_counter(&dir), m);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
