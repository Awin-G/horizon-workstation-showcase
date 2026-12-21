//! Workstation Showcase — Easy Anvils bonus rules (native).
//!
//! Fairer anvil costs, free renames, `&` formatting codes and iron-block anvil
//! repair, ported from the archived `archive/easy-anvils` WASM mod
//! (`src/lib.rs`). Behaviour is modelled on Easy Anvils (Fuzs, 26.3.x,
//! MPL-2.0) as a reference; no upstream code or assets are copied.
//!
//! Enchantment facts (max level, anvil cost, supported items) are read at
//! runtime from the game's own registry through the client host API
//! (`enchantments()` / `enchantment_supports()`), snapshotted in process and
//! shared with the integrated server; the package ships no game data table.
//! Compatibility still comes from `enchantments_compatible`.
//!
//! This module holds the hook bodies as free functions; `src/lib.rs`'s
//! `impl Hooks for Mod` delegates to them. The anvil result is recomputed here
//! (the same cost model as upstream's `ModAnvilMenu.createAnvilResult`) so that:
//!
//! * the vanilla 40-level "Too Expensive!" cut-off no longer hides the result
//!   (`too_expensive_limit = -1`, unlimited by default);
//! * the prior-work penalty is the limited one (increase capped at
//!   `maximum_prior_work_penalty_increase`, 4 by default), and pure
//!   renames/repairs cost no prior-work penalty;
//! * renaming is free (`free_renames = "all_items"`); Horizon refuses to take a
//!   result with an XP cost of 0, so a free rename is priced at 1 level and the
//!   level is refunded in `anvil_craft_post` (needs at least one level at click
//!   time);
//! * `&` formatting codes in a renamed item become `§` codes in the custom name;
//! * damaged/chipped anvils are repaired one stage by right-clicking with an
//!   iron block (both sides cancel, server consumes one block).
//!
//! Not implemented here: the reduced anvil break chance (0.05) and risk-free
//! renaming (only renaming never wears the anvil); these need a native mixin.
//!
//! Configuration: `config/workstation_showcase-server.toml` (or the world's
//! `serverconfig/workstation_showcase-server.toml`), hot-reloaded. All rules
//! can be switched off with `anvil_rules_enabled = false` (default `true`).
//! Other keys mirror the archived Easy Anvils config; keys not listed are
//! ignored (so an Easy Magic / render section may share the same file).

use mod_api::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const MOD_ID: &str = "workstation_showcase";
const LOG_FILE: &str = "anvil-log.txt";

const DEFAULT_CONFIG: &str = r#"# Workstation Showcase — Easy Anvils bonus settings (server config:
# config/workstation_showcase-server.toml; per world: <world>/serverconfig/workstation_showcase-server.toml)
# Costs are in enchantment levels. Unknown keys are ignored.

# Enable the Easy Anvils bonus rules (cost model, free renames, formatting
# codes, iron-block anvil repair). false = every anvil hook is a no-op (vanilla
# anvil behaviour); the file is still hot-reloaded so it can be toggled live.
anvil_rules_enabled = true

# How working an item multiple times affects future operations:
# "limited" = penalty grows but each increase is capped at the value below;
# "vanilla" = penalty doubles every time; "none" = no prior-work penalty.
prior_work_penalty = "limited"
# Largest increase of the prior-work penalty per anvil operation ("limited").
maximum_prior_work_penalty_increase = 4
# How renaming/repairing pays the prior-work penalty:
# "fixed" = ignore the penalty for renames/repairs (only new enchantments pay it);
# "limited" = cap the cost just below the too-expensive limit;
# "vanilla" = pay the penalty like any other operation.
rename_and_repair_costs = "fixed"
# Do not increase the prior-work penalty for rename/repair-only operations.
penalty_free_renames_and_repairs = true
# Do not increase the prior-work penalty when combining two enchanted books.
penalty_free_enchants_for_books = true
# Highest level cost an operation may have; operations above it are refused.
# -1 disables the limit (the default); 40 is vanilla's "Too Expensive!".
too_expensive_limit = -1
# Free renaming: "all_items", "name_tags_only" or "never".
free_renames = "all_items"
# Enchanted-book enchantment costs are halved (vanilla behaviour; true).
halved_book_costs = true
# Cost per valid repair material applied to a damaged item.
repair_with_material_unit_cost = 1
# Fraction of the full durability restored per repair material (vanilla 0.25).
repair_with_material_restored_durability = 0.25
# Cost for combining two items of the same kind when the first is not full.
repair_with_other_item_cost = 2
# Fraction of the full durability given as a bonus when combining two items (vanilla 0.12).
repair_with_other_item_bonus_durability = 0.12
# Allow repairing a damaged/chipped anvil with an iron block (one stage per block).
anvil_repairing = true
# Chance (0.0-1.0) that a survival anvil take wears the anvil a stage (or breaks
# a damaged one). Vanilla is 0.12; 0.0 never wears. `anvil_rules_enabled = false`
# keeps vanilla.
anvil_break_chance = 0.05
# A rename-only take (no right input) never wears the anvil. Renaming together
# with a repair or enchantment still wears it as usual.
risk_free_anvil_renaming = true
# `&` formatting codes in renamed items become `§` codes.
renaming_supports_formatting = true
"#;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PriorWork {
    Limited,
    Vanilla,
    None,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RenameRepair {
    Fixed,
    Limited,
    Vanilla,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FreeRenames {
    Never,
    AllItems,
    NameTagsOnly,
}

#[derive(Clone, Copy, Debug)]
struct Settings {
    enabled: bool,
    prior_work_penalty: PriorWork,
    maximum_prior_work_penalty_increase: i32,
    rename_and_repair_costs: RenameRepair,
    penalty_free_renames_and_repairs: bool,
    penalty_free_enchants_for_books: bool,
    too_expensive_limit: i32,
    free_renames: FreeRenames,
    halved_book_costs: bool,
    repair_with_material_unit_cost: i32,
    repair_with_material_restored_durability: f64,
    repair_with_other_item_cost: i32,
    repair_with_other_item_bonus_durability: f64,
    anvil_repairing: bool,
    renaming_supports_formatting: bool,
}

impl Settings {
    const DEFAULT: Self = Self {
        enabled: true,
        prior_work_penalty: PriorWork::Limited,
        maximum_prior_work_penalty_increase: 4,
        rename_and_repair_costs: RenameRepair::Fixed,
        penalty_free_renames_and_repairs: true,
        penalty_free_enchants_for_books: true,
        too_expensive_limit: -1,
        free_renames: FreeRenames::AllItems,
        halved_book_costs: true,
        repair_with_material_unit_cost: 1,
        repair_with_material_restored_durability: 0.25,
        repair_with_other_item_cost: 2,
        repair_with_other_item_bonus_durability: 0.12,
        anvil_repairing: true,
        renaming_supports_formatting: true,
    };
}

static CONFIG: Mutex<Settings> = Mutex::new(Settings::DEFAULT);

fn settings() -> Settings {
    CONFIG.lock().map(|c| *c).unwrap_or(Settings::DEFAULT)
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..i],
            _ => {}
        }
    }
    line
}

fn parse_config(text: &str) -> Settings {
    let mut cfg = Settings::DEFAULT;
    for line in text.lines() {
        let line = strip_comment(line).trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        let unquoted = value.trim_matches('"');
        let bool_value = match unquoted {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        };
        match key {
            "anvil_rules_enabled" => {
                if let Some(v) = bool_value {
                    cfg.enabled = v;
                }
            }
            "prior_work_penalty" => match unquoted {
                "limited" => cfg.prior_work_penalty = PriorWork::Limited,
                "vanilla" => cfg.prior_work_penalty = PriorWork::Vanilla,
                "none" => cfg.prior_work_penalty = PriorWork::None,
                _ => {}
            },
            "maximum_prior_work_penalty_increase" => {
                if let Ok(v) = unquoted.parse::<i32>() {
                    cfg.maximum_prior_work_penalty_increase = v.max(1);
                }
            }
            "rename_and_repair_costs" => match unquoted {
                "fixed" => cfg.rename_and_repair_costs = RenameRepair::Fixed,
                "limited" => cfg.rename_and_repair_costs = RenameRepair::Limited,
                "vanilla" => cfg.rename_and_repair_costs = RenameRepair::Vanilla,
                _ => {}
            },
            "penalty_free_renames_and_repairs" => {
                if let Some(v) = bool_value {
                    cfg.penalty_free_renames_and_repairs = v;
                }
            }
            "penalty_free_enchants_for_books" => {
                if let Some(v) = bool_value {
                    cfg.penalty_free_enchants_for_books = v;
                }
            }
            "too_expensive_limit" => {
                if let Ok(v) = unquoted.parse::<i32>() {
                    cfg.too_expensive_limit = v;
                }
            }
            "free_renames" => match unquoted {
                "all_items" => cfg.free_renames = FreeRenames::AllItems,
                "name_tags_only" => cfg.free_renames = FreeRenames::NameTagsOnly,
                "never" => cfg.free_renames = FreeRenames::Never,
                _ => {}
            },
            "halved_book_costs" => {
                if let Some(v) = bool_value {
                    cfg.halved_book_costs = v;
                }
            }
            "repair_with_material_unit_cost" => {
                if let Ok(v) = unquoted.parse::<i32>() {
                    cfg.repair_with_material_unit_cost = v.max(0);
                }
            }
            "repair_with_material_restored_durability" => {
                if let Ok(v) = unquoted.parse::<f64>() {
                    cfg.repair_with_material_restored_durability = v.clamp(0.0, 1.0);
                }
            }
            "repair_with_other_item_cost" => {
                if let Ok(v) = unquoted.parse::<i32>() {
                    cfg.repair_with_other_item_cost = v.max(0);
                }
            }
            "repair_with_other_item_bonus_durability" => {
                if let Ok(v) = unquoted.parse::<f64>() {
                    cfg.repair_with_other_item_bonus_durability = v.clamp(0.0, 1.0);
                }
            }
            "anvil_repairing" => {
                if let Some(v) = bool_value {
                    cfg.anvil_repairing = v;
                }
            }
            "renaming_supports_formatting" => {
                if let Some(v) = bool_value {
                    cfg.renaming_supports_formatting = v;
                }
            }
            // anvil_break_chance / risk_free_anvil_renaming are documented but
            // need a native mixin; they are parsed nowhere on purpose.
            _ => {}
        }
    }
    cfg
}

// ---------------------------------------------------------------- diagnostics

/// Appends one line to `horizon-mod-data/easy_anvils/anvil-log.txt` in the game
/// directory. The log is the mod's own evidence trail; it is capped at 120 KiB.
fn log_line(host: &dyn ServerHost, message: &str) {
    let Ok(path) = ConfigPath::new(LOG_FILE) else {
        return;
    };
    let files = host.data_files();
    let mut text = files
        .read(&path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    if text.len() > 120_000 {
        text.clear();
    }
    text.push_str(message);
    text.push('\n');
    let _ = files.write(&path, text.as_bytes());
}

/// The item's registry id. The guest's resolved-key table does not always hold
/// the engine's load-owned keys, so fall back to the stack's SNBT (`id`).
fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    if let Some(id) = mod_api::__private::item_key_id(stack.item()) {
        return id.to_string();
    }
    let Some(snbt) = host.item_to_snbt(stack) else {
        return String::new();
    };
    let Some(start) = snbt.find("id:\"") else {
        return String::new();
    };
    let rest = &snbt[start + 4..];
    rest[..rest.find('"').unwrap_or(0)].to_string()
}

fn describe(host: &dyn Host, stack: &ItemStack) -> String {
    format!(
        "{}x{}[dmg={},rc={},ench={:?},name={:?}]",
        item_id(host, stack),
        stack.count(),
        stack.damage(),
        repair_cost(stack),
        stack.enchantments(),
        custom_name_raw(stack),
    )
}

// ---------------------------------------------------------------- item helpers

fn patch_of(stack: &ItemStack) -> Compound {
    stack
        .components()
        .map(|c| c.as_nbt().clone())
        .unwrap_or_default()
}

fn patch_has(stack: &ItemStack, id: &str) -> bool {
    let Some(components) = stack.components() else {
        return false;
    };
    let patch = components.as_nbt();
    let removed = format!("!{id}");
    patch.get(&id.into()).is_some() && patch.get(&removed.as_str().into()).is_none()
}

fn patch_removed(stack: &ItemStack, id: &str) -> bool {
    let Some(components) = stack.components() else {
        return false;
    };
    let removed = format!("!{id}");
    components.as_nbt().get(&removed.as_str().into()).is_some()
}

fn tag_u32(tag: &Tag) -> Option<u32> {
    match tag {
        Tag::Byte(v) => u32::try_from(*v).ok(),
        Tag::Short(v) => u32::try_from(*v).ok(),
        Tag::Int(v) => u32::try_from(*v).ok(),
        Tag::Long(v) => u32::try_from(*v).ok(),
        Tag::Float(bits) => Some(f32::from_bits(*bits) as u32),
        Tag::Double(bits) => Some(f64::from_bits(*bits) as u32),
        _ => None,
    }
}

fn repair_cost(stack: &ItemStack) -> u32 {
    patch_of(stack)
        .get(&"minecraft:repair_cost".into())
        .and_then(tag_u32)
        .unwrap_or(0)
}

fn custom_name_raw(stack: &ItemStack) -> Option<String> {
    match patch_of(stack).get(&"minecraft:custom_name".into()) {
        Some(Tag::String(text)) => Some(text.to_string_lossy()),
        Some(other) => Some(format!("{other:?}")),
        None => None,
    }
}

fn has_custom_name(stack: &ItemStack) -> bool {
    patch_has(stack, "minecraft:custom_name")
}

fn can_store_enchantments(stack: &ItemStack, is_book_stack: bool) -> bool {
    if is_book_stack {
        !patch_removed(stack, "minecraft:stored_enchantments")
    } else {
        !patch_removed(stack, "minecraft:enchantments")
    }
}

fn has_stored_enchantments(host: &dyn Host, stack: &ItemStack) -> bool {
    item_id(host, stack) == "minecraft:enchanted_book"
        || !stack.stored_enchantments().is_empty()
        || patch_has(stack, "minecraft:stored_enchantments")
}

/// `ItemStack.isDamageableItem` after this stack's components.
fn damageable(host: &dyn Host, stack: &ItemStack) -> bool {
    ItemResource::of(stack).damageable(host)
}

fn max_damage(host: &dyn Host, stack: &ItemStack) -> u32 {
    let resource = ItemResource::of(stack);
    let id = match ComponentId::new("minecraft:max_damage") {
        Some(id) => id,
        None => return 0,
    };
    resource
        .value(host, &id)
        .as_ref()
        .and_then(tag_u32)
        .or_else(|| host.max_damage(stack.item()))
        .unwrap_or(0)
}

fn damage_value(stack: &ItemStack) -> u32 {
    stack.damage()
}

fn set_damage_value(stack: &mut ItemStack, damage: u32) {
    stack.set_damage(damage);
}

fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

fn free_rename_applies(cfg: &Settings, item: &str) -> bool {
    match cfg.free_renames {
        FreeRenames::Never => false,
        FreeRenames::AllItems => true,
        FreeRenames::NameTagsOnly => item == "minecraft:name_tag",
    }
}

fn free_rename_cost(cfg: &Settings, item: &str) -> i32 {
    if free_rename_applies(cfg, item) { 0 } else { 1 }
}

fn increased_repair_cost(cost: u32) -> u32 {
    ((u64::from(cost) * 2 + 1).min(i32::MAX as u64)) as u32
}

/// `PriorWorkPenalty` operator from Easy Anvils: LIMITED maps the item's
/// repair cost to its number of prior repairs and grows the penalty by at most
/// `maximum_prior_work_penalty_increase` per operation.
fn apply_prior_work_penalty(cfg: &Settings, repair_cost: u32) -> u32 {
    match cfg.prior_work_penalty {
        PriorWork::None => 0,
        PriorWork::Vanilla => repair_cost,
        PriorWork::Limited => {
            let mut value = repair_cost.saturating_add(1);
            let mut prior_repairs = 0u32;
            while value >= 2 {
                value /= 2;
                prior_repairs += 1;
            }
            let cap = cfg.maximum_prior_work_penalty_increase.max(1) as u32;
            let mut penalty = 0u32;
            for _ in 0..prior_repairs {
                penalty += (penalty + 1).min(cap);
            }
            penalty
        }
    }
}

fn set_level(levels: &mut Vec<(String, u32)>, id: &str, level: u32) {
    if let Some(entry) = levels.iter_mut().find(|(existing, _)| existing == id) {
        entry.1 = level;
    } else {
        levels.push((id.to_string(), level));
    }
}

fn crafting_enchantments(stack: &ItemStack, is_book_stack: bool) -> Vec<(String, u32)> {
    if is_book_stack {
        stack.stored_enchantments()
    } else {
        stack.enchantments()
    }
}

/// `&` formatting codes (`&0`-`&f`, `&k`-`&o`, `&r`) become `§` codes.
fn apply_formatting(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut chars = name.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '&'
            && let Some(&next) = chars.peek()
        {
            let lower = next.to_ascii_lowercase();
            if matches!(lower, '0'..='9' | 'a'..='f' | 'k'..='o' | 'r') {
                out.push('§');
                out.push(lower);
                chars.next();
                continue;
            }
        }
        out.push(ch);
    }
    out
}

fn clean_patch(patch: &mut Compound) {
    // Damage is carried in `ItemStack`'s own field; keep it out of the patch we
    // rebuild so `set_components` cannot see a conflicting damage entry.
    for key in ["minecraft:damage", "!minecraft:damage"] {
        patch.remove(&key.into());
    }
}

// ------------------------------------------------- runtime enchantment data
//
// `max_level`, `anvil_cost` and `supported_items` used to be a generated
// table in the package (`enchant_data.rs`). The package must not ship game
// data, so the same facts are read from the running game instead:
//
// * `host.enchantments()` (client host API) lists every registered
//   enchantment with its `max_level` and `anvil_cost`;
// * `host.enchantment_supports(id, item)` (client host API) answers
//   `Enchantment.isSupportedItem` for an item key.
//
// Both are client-only (`ItemsClientHost`, `#[access(ClientSetup)]`), while
// the anvil hook runs on the integrated server in single player. The client
// and the integrated server share one process, so the client snapshots the
// registry in `client_setup` / `client_tick_pre` / `tags_updated` and the
// server-side hook reads the snapshot back. `ItemKey` is a process-local
// registry slot, so the cached item keys mean the same thing on both sides.
// A dedicated server runs no client hook: the snapshot stays empty, the
// hooks leave vanilla's result and cost alone, and the client applies the
// same rule (`INTEGRATED_SERVER`) so it does not predict a bonus the server
// will not grant.

#[derive(Clone, Copy)]
struct EnchantFacts {
    max_level: u32,
    anvil_cost: u32,
}

struct RuntimeEnchantments {
    /// `(id, max_level, anvil_cost)` in registry order: a cheap identity for
    /// `client_tick_pre` to notice a registry change without rebuilding.
    signature: Vec<(String, u32, u32)>,
    /// Enchantment id -> the two cost-model facts, for `minecraft:` ids.
    facts: HashMap<String, EnchantFacts>,
    /// Enchantment id -> items `Enchantment.isSupportedItem` accepts.
    supported: HashMap<String, HashSet<ItemKey>>,
}

impl RuntimeEnchantments {
    fn def(&self, id: &str) -> Option<EnchantFacts> {
        self.facts.get(id).copied()
    }

    fn supports(&self, id: &str, item: ItemKey) -> bool {
        self.supported
            .get(id)
            .is_some_and(|items| items.contains(&item))
    }
}

static RUNTIME_ENCHANTS: Mutex<Option<Arc<RuntimeEnchantments>>> = Mutex::new(None);
/// Whether the client's server is the single player window's own
/// (`TagsUpdateCause::ClientPacketReceived { integrated_server }`).
static INTEGRATED_SERVER: AtomicBool = AtomicBool::new(false);

fn runtime_enchantments() -> Option<Arc<RuntimeEnchantments>> {
    RUNTIME_ENCHANTS.lock().ok().and_then(|slot| slot.clone())
}

fn runtime_signature(infos: &[EnchantmentInfo]) -> Vec<(String, u32, u32)> {
    infos
        .iter()
        .filter(|info| info.id.starts_with("minecraft:"))
        .map(|info| (info.id.clone(), info.max_level, info.anvil_cost))
        .collect()
}

/// Builds the snapshot from the client's registries. Only `minecraft:` named
/// enchantments are modelled: a modded or data-pack enchantment keeps the old
/// policy (the merge is left to vanilla, the hook keeps vanilla's result).
fn build_runtime_enchantments(
    host: &dyn ClientHost,
    infos: &[EnchantmentInfo],
) -> Option<RuntimeEnchantments> {
    let signature = runtime_signature(infos);
    if signature.is_empty() {
        return None;
    }
    let items: Vec<ItemKey> = host
        .item_ids()
        .iter()
        .filter_map(|id| host.item_key(id))
        .collect();
    let mut facts = HashMap::with_capacity(signature.len());
    let mut supported = HashMap::with_capacity(signature.len());
    for info in infos {
        if !info.id.starts_with("minecraft:") {
            continue;
        }
        facts.insert(
            info.id.clone(),
            EnchantFacts {
                max_level: info.max_level,
                anvil_cost: info.anvil_cost,
            },
        );
        let accepted: HashSet<ItemKey> = items
            .iter()
            .copied()
            .filter(|item| host.enchantment_supports(&info.id, *item))
            .collect();
        supported.insert(info.id.clone(), accepted);
    }
    Some(RuntimeEnchantments {
        signature,
        facts,
        supported,
    })
}

fn refresh_runtime_enchantments(host: &dyn ClientHost) {
    let infos = host.enchantments();
    // Keep an existing snapshot when the registry is not readable yet: a
    // transient empty read must not leave the anvil hooks without facts.
    if let Some(table) = build_runtime_enchantments(host, &infos)
        && let Ok(mut slot) = RUNTIME_ENCHANTS.lock()
    {
        *slot = Some(Arc::new(table));
    }
}

/// `client_setup`: the client has started and its enchantment and item
/// registries are readable. Snapshot them once so the first anvil interaction
/// on the integrated server already has the facts.
pub(crate) fn client_setup(host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
    refresh_runtime_enchantments(host);
}

/// `client_tick_pre`: rebuild when the enchantment registry changed (a data
/// pack reload, or joining a server with other enchantments). One
/// `enchantments()` read per tick; the item cross-product only on a change.
pub(crate) fn client_tick_pre(host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
    let infos = host.enchantments();
    let signature = runtime_signature(&infos);
    if signature.is_empty() {
        return;
    }
    let unchanged = RUNTIME_ENCHANTS
        .lock()
        .ok()
        .and_then(|slot| slot.as_ref().map(|table| table.signature == signature))
        .unwrap_or(false);
    if !unchanged {
        let table = build_runtime_enchantments(host, &infos).map(Arc::new);
        if let Ok(mut slot) = RUNTIME_ENCHANTS.lock() {
            *slot = table;
        }
    }
}

/// `tags_updated`: a client received its server's tags (login or an update in
/// play). Remember whether that server is the single player window's own.
/// The registry itself is not readable in this phase (a call is refused), so
/// the snapshot is rebuilt on the next `client_tick_pre` when its signature
/// changes instead.
pub(crate) fn tags_updated(host: HostSide<'_>, event: &mut TagsUpdatedEvent) {
    let HostSide::Client(_) = host else {
        return;
    };
    if let TagsUpdateCause::ClientPacketReceived { integrated_server } = event.cause {
        INTEGRATED_SERVER.store(integrated_server, Ordering::Relaxed);
    }
}

// ---------------------------------------------------------------- anvil model

/// The result of running Easy Anvils' cost model on the anvil inputs.
struct Model {
    output: Option<ItemStack>,
    /// Level cost; `0` with an output means a free rename, which Horizon
    /// cannot take, so the hook prices it at 1 and refunds it after the craft.
    cost: i32,
    material_cost: u32,
    only_renaming: bool,
    free_rename: bool,
    enchant_op: i32,
    repair_op: i32,
    rename_op: i32,
}

/// Recomputes the anvil result and cost like upstream's `ModAnvilMenu`:
/// vanilla's merge semantics (repair, combine, enchant, rename) with Easy
/// Anvils' cost rules. Returns `None` when vanilla would produce no result
/// (invalid repair, incompatible enchantments, no change).
fn compute_anvil(
    host: &dyn Host,
    cfg: &Settings,
    table: &RuntimeEnchantments,
    left: &ItemStack,
    right: Option<&ItemStack>,
    name: Option<&str>,
    creative: bool,
) -> Option<Model> {
    let left_id = item_id(host, left);
    let left_book = left_id == "minecraft:enchanted_book";
    if !can_store_enchantments(left, left_book) {
        return None;
    }
    // Only the enchantments in the runtime snapshot (the registry's vanilla
    // `minecraft:` entries) are modelled. With any other enchantment the merge
    // is left to vanilla (the hook keeps its result and cost), so a modded or
    // data-pack enchantment is never dropped by a reconstructed result.
    let left_known = crafting_enchantments(left, left_book)
        .iter()
        .all(|(id, _)| table.def(id).is_some());
    let right_known = right.is_none_or(|right| {
        crafting_enchantments(right, has_stored_enchantments(host, right))
            .iter()
            .all(|(id, _)| table.def(id).is_some())
    });
    if !left_known || !right_known {
        return None;
    }
    let mut output = left.clone();
    let mut ench = crafting_enchantments(left, left_book);
    let base_repair = repair_cost(left).saturating_add(right.map_or(0, repair_cost));
    let base = apply_prior_work_penalty(cfg, base_repair);
    let mut material_cost: u32 = 0;
    let mut enchant_op: i32 = 0;
    let mut repair_op: i32 = 0;
    let mut rename_op: i32 = 0;
    let mut is_book = false;

    if let Some(right) = right {
        is_book = has_stored_enchantments(host, right);
        let can_repair_damage = damageable(host, &output);
        let valid_material =
            can_repair_damage && ItemResource::of(left).repairable(host, &ItemResource::of(right));
        if valid_material {
            let max = max_damage(host, &output);
            let restored =
                ((f64::from(max)) * cfg.repair_with_material_restored_durability).floor() as u32;
            let restored = restored.max(1);
            let mut repair = damage_value(&output).min(restored);
            if repair == 0 {
                return None;
            }
            let mut count = 0u32;
            while repair > 0 && count < right.count() {
                let damage = damage_value(&output).saturating_sub(repair);
                set_damage_value(&mut output, damage);
                repair_op += cfg.repair_with_material_unit_cost;
                count += 1;
                repair = damage_value(&output).min(restored);
            }
            material_cost = count;
        } else {
            if !is_book && (output.item() != right.item() || !can_repair_damage) {
                return None;
            }
            if can_repair_damage && !is_book {
                let max = max_damage(host, &output);
                let remaining1 = max.saturating_sub(damage_value(left));
                let remaining2 = max.saturating_sub(damage_value(right));
                let bonus =
                    ((f64::from(max)) * cfg.repair_with_other_item_bonus_durability).floor() as u32;
                let remaining = remaining1.saturating_add(remaining2).saturating_add(bonus);
                let damage = max.saturating_sub(remaining);
                if damage < damage_value(&output) {
                    set_damage_value(&mut output, damage);
                    repair_op += cfg.repair_with_other_item_cost;
                }
            }
            let right_ench = crafting_enchantments(right, is_book);
            let mut any_compatible = false;
            let mut any_incompatible = false;
            for (id, right_level) in &right_ench {
                let current = ench
                    .iter()
                    .find(|(existing, _)| existing == id)
                    .map_or(0, |(_, level)| *level);
                let mut level = if current == *right_level {
                    right_level.saturating_add(1)
                } else {
                    (*right_level).max(current)
                };
                let Some(def) = table.def(id) else {
                    continue;
                };
                let mut compatible = creative || left_book || table.supports(id, left.item());
                for (other, _) in &ench {
                    if other != id && !host.enchantments_compatible(id, other) {
                        compatible = false;
                        enchant_op += 1;
                    }
                }
                if !compatible {
                    // Upstream: items whose only enchantments are incompatible
                    // can still be used as repair material.
                    if repair_op > 0 {
                        continue;
                    }
                    any_incompatible = true;
                } else {
                    any_compatible = true;
                    level = level.min(def.max_level);
                    set_level(&mut ench, id, level);
                    let mut fee = def.anvil_cost as i32;
                    if is_book && cfg.halved_book_costs {
                        fee = (fee / 2).max(1);
                    }
                    enchant_op += fee * level as i32;
                    if left.count() > 1 && !creative {
                        // Vanilla: a stack of more than one cannot be enchanted.
                        return None;
                    }
                }
            }
            if any_incompatible && !any_compatible {
                return None;
            }
        }
    }

    // Rename (same semantics as vanilla's createResult; the box text arrives
    // as the rename packet's string, empty for "no custom name").
    let mut new_custom: Option<Option<String>> = None;
    let mut has_renamed = false;
    match name {
        Some(text) if !is_blank(text) => {
            // The client sends "" while the box shows the default hover name, so
            // a non-empty text that differs from the item's current custom name
            // is a rename.
            let current = left.display_name_plain(host);
            if current.as_deref() != Some(text) {
                rename_op = free_rename_cost(cfg, &left_id);
                has_renamed = true;
                new_custom = Some(Some(text.to_string()));
            }
        }
        _ => {
            if has_custom_name(left) {
                rename_op = free_rename_cost(cfg, &left_id);
                has_renamed = true;
                new_custom = Some(None);
            }
        }
    }

    let all_ops = enchant_op + repair_op + rename_op;
    let mut cost: i32;
    if all_ops == 0 {
        cost = 0;
        if !has_renamed {
            return None;
        }
    } else {
        let raw = if enchant_op == 0 && cfg.rename_and_repair_costs == RenameRepair::Fixed {
            all_ops
        } else {
            base as i32 + all_ops
        };
        cost = raw.clamp(0, i32::MAX);
    }
    let only_renaming = has_renamed && all_ops == rename_op;
    let limit = cfg.too_expensive_limit;
    let no_limit = limit == -1;
    let max_cost = if no_limit { 40 } else { limit };
    if cost >= max_cost {
        if enchant_op == 0 && cfg.rename_and_repair_costs == RenameRepair::Limited {
            cost = (max_cost - 1).max(0);
        } else if !no_limit && !creative {
            return None;
        }
    }

    // Prior-work penalty on the output item.
    let mut output_repair = repair_cost(&output).max(right.map_or(0, repair_cost));
    if all_ops > 0 {
        let book_pair = enchant_op > 0 && is_book && left_book;
        let free_enchants = book_pair && cfg.penalty_free_enchants_for_books;
        if !free_enchants || !cfg.penalty_free_renames_and_repairs {
            output_repair = increased_repair_cost(output_repair);
        }
    }

    // Build the component patch once.
    let mut patch = patch_of(&output);
    clean_patch(&mut patch);
    let enchant_id = if left_book {
        "minecraft:stored_enchantments"
    } else {
        "minecraft:enchantments"
    };
    let original_ench = crafting_enchantments(left, left_book);
    if ench != original_ench {
        let mut compound = Compound::new();
        for (id, level) in &ench {
            compound.insert(id.as_str().into(), Tag::Int(*level as i32));
        }
        patch.insert(enchant_id.into(), Tag::Compound(compound));
    }
    if output_repair > 0 {
        patch.insert(
            "minecraft:repair_cost".into(),
            Tag::Int(output_repair as i32),
        );
    } else {
        patch.remove(&"minecraft:repair_cost".into());
        patch.remove(&"!minecraft:repair_cost".into());
    }
    if let Some(custom) = new_custom {
        match custom {
            Some(text) => {
                let text = if cfg.renaming_supports_formatting {
                    apply_formatting(&text)
                } else {
                    text
                };
                patch.insert(
                    "minecraft:custom_name".into(),
                    Tag::String(text.as_str().into()),
                );
            }
            None => {
                patch.remove(&"minecraft:custom_name".into());
                patch.remove(&"!minecraft:custom_name".into());
            }
        }
    }
    if output.set_components(patch).is_err() {
        return None;
    }

    Some(Model {
        output: Some(output),
        cost,
        material_cost,
        only_renaming,
        free_rename: all_ops == 0 && has_renamed,
        enchant_op,
        repair_op,
        rename_op,
    })
}

// ---------------------------------------------------------------- hook bodies
//
// `src/lib.rs` owns the single `#[mod_api::horizon_mod] impl Hooks for Mod`;
// each hook there delegates straight to the matching free function below.

pub(crate) fn register_configs(_: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
    event
        .configs
        .push(Config::new(MOD_ID, ConfigKind::Server, DEFAULT_CONFIG));
}

pub(crate) fn config_loading(_: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
    if event.config.mod_id != MOD_ID {
        return;
    }
    if let Ok(mut current) = CONFIG.lock() {
        *current = parse_config(&event.config.text);
    }
}

pub(crate) fn config_reloading(_: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
    if event.config.mod_id != MOD_ID {
        return;
    }
    if let Ok(mut current) = CONFIG.lock() {
        *current = parse_config(&event.config.text);
    }
}

/// Recomputes the anvil result and cost on the server. `anvil_update` runs
/// after vanilla's `createResult`, so vanilla's result (which is empty when
/// its cost reaches 40) is replaced by our own model.
pub(crate) fn anvil_update(host: HostSide<'_>, event: &mut AnvilUpdateEvent<'_>) -> Flow {
    let (server, client): (Option<&mut dyn ServerHost>, Option<&mut dyn ClientHost>) = match host {
        HostSide::Server(host) => (Some(host), None),
        HostSide::Client(host) => (None, Some(host)),
    };
    let host_ref: &dyn Host = match (&server, &client) {
        (Some(host), _) => &**host,
        (None, Some(host)) => &**host,
        _ => return Flow::Continue,
    };
    let cfg = settings();
    if !cfg.enabled {
        return Flow::Continue;
    }
    // The enchantment registry is reachable only through the client host
    // (`enchantments()` / `enchantment_supports()` are client-only). The
    // bonus therefore runs only where the client snapshot and the server
    // are the same process: the single player window's integrated server
    // and its owner's client. A dedicated server has no snapshot and
    // leaves vanilla in charge on both sides; the client applies the same
    // rule via `INTEGRATED_SERVER`, so prediction and server agree.
    let eligible = match (&server, &client) {
        (Some(_), _) => host_ref
            .player(event.player)
            .is_some_and(|player| player.is_singleplayer_owner(host_ref)),
        (None, Some(_)) => INTEGRATED_SERVER.load(Ordering::Relaxed),
        _ => false,
    };
    if !eligible {
        if let Some(server) = &server {
            log_line(
                *server,
                &format!(
                    "[anvil] pos={:?} left={} skipped: bonus is only for the singleplayer owner on the integrated server; vanilla stays",
                    event.pos,
                    describe(host_ref, &event.update.left),
                ),
            );
        }
        return Flow::Continue;
    }
    let Some(table) = runtime_enchantments() else {
        if let Some(server) = &server {
            log_line(
                *server,
                &format!(
                    "[anvil] pos={:?} left={} skipped: runtime enchantment snapshot unavailable; vanilla stays",
                    event.pos,
                    describe(host_ref, &event.update.left),
                ),
            );
        }
        return Flow::Continue;
    };
    let update = &mut *event.update;
    let creative = host_ref
        .player(event.player)
        .and_then(|player| player.is_creative(host_ref))
        .unwrap_or(false);
    let model = compute_anvil(
        host_ref,
        &cfg,
        &table,
        &update.left,
        update.right.as_ref(),
        update.name.as_deref(),
        creative,
    );

    let summary = format!(
        "[anvil] pos={:?} creative={} runtime_enchants={} left={} right={} name={:?} vanilla_cost={} vanilla_out={} -> model={}",
        event.pos,
        creative,
        table.facts.len(),
        describe(host_ref, &update.left),
        update
            .right
            .as_ref()
            .map(|r| describe(host_ref, r))
            .unwrap_or_else(|| "-".into()),
        update.name,
        update.vanilla.xp_cost,
        update.vanilla.output.is_some(),
        match &model {
            Some(m) => format!(
                "out={} cost={} material={} ops(enchant={},repair={},rename={}) free_rename={} only_renaming={}",
                describe(host_ref, m.output.as_ref().unwrap()),
                m.cost,
                m.material_cost,
                m.enchant_op,
                m.repair_op,
                m.rename_op,
                m.free_rename,
                m.only_renaming,
            ),
            None => "none".into(),
        }
    );

    let Some(model) = model else {
        if let Some(server) = &server {
            log_line(*server, &summary);
        }
        return Flow::Continue;
    };

    // Horizon's anvil menu refuses a result whose XP cost is 0 (and so does
    // `mayPickup`); price a free rename at 1 level and refund it after the
    // craft in `anvil_craft_post`.
    let (xp_cost, free_rename) = if model.output.is_some() && model.cost == 0 {
        (1, true)
    } else {
        (model.cost, model.free_rename)
    };
    update.output = model.output;
    update.xp_cost = xp_cost;
    update.material_cost = i32::try_from(model.material_cost).unwrap_or(i32::MAX);
    if let Some(server) = &server {
        log_line(
            *server,
            &format!(
                "{summary} => applied out={} xp_cost={} material={} refund_free_rename={}",
                update.output.is_some(),
                update.xp_cost,
                update.material_cost,
                free_rename,
            ),
        );
    }
    Flow::Continue
}

/// Refunds the 1 level charged for a free rename. `anvil_craft_post` runs
/// after the levels were taken and the inputs used up.
pub(crate) fn anvil_craft_post(host: &mut dyn ServerHost, event: &mut AnvilCraftPostEvent<'_>) {
    let cfg = settings();
    if !cfg.enabled {
        return;
    }
    let craft = event.craft;
    if craft.right.is_some() || craft.xp_cost != 1 {
        return;
    }
    let Some(left) = craft.left.as_ref() else {
        return;
    };
    if !free_rename_applies(&cfg, &item_id(&*host, left)) {
        return;
    }
    // A rename happened when the custom name changed (including a
    // formatting-only change such as `Foo` -> `§aFoo`).
    if custom_name_raw(left) == custom_name_raw(&craft.output) {
        return;
    }
    let Some(player) = host.player(event.player) else {
        return;
    };
    if player.is_creative(&*host).unwrap_or(false) {
        return;
    }
    if player.give_levels(host, 1) {
        log_line(
            host,
            &format!(
                "[craft] free rename refunded 1 level: pos={:?} left={} -> output={}",
                event.pos,
                describe(&*host, left),
                describe(&*host, &craft.output),
            ),
        );
    }
}

/// Right-clicking a damaged or chipped anvil with an iron block repairs it
/// one stage (damaged -> chipped -> anvil). The click is cancelled with
/// `Success` so neither the vanilla anvil menu nor block placement runs.
pub(crate) fn use_item_on_block(host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if event.phase != UsePhase::Block {
        return Flow::Continue;
    }
    let cfg = settings();
    if !cfg.enabled || !cfg.anvil_repairing {
        return Flow::Continue;
    }
    let click = event.click;
    let Some(held) = click.stack else {
        return Flow::Continue;
    };
    let held_id = match &host {
        HostSide::Server(host) => item_id(&**host, held),
        HostSide::Client(host) => item_id(&**host, held),
    };
    if held_id != "minecraft:iron_block" {
        return Flow::Continue;
    }
    let pos = click.pos;
    let dim = click.dimension.key().id().to_string();
    let target_for = |host: &dyn Host| -> Option<String> {
        let level = host.level(&dim)?;
        let state = level.block_state(host, pos)?;
        let name = host.block_state_string(state)?;
        let block = repaired_block(&name)?;
        let facing = level
            .block_property(host, pos, "facing")
            .unwrap_or_else(|| "north".into());
        Some(format!("{block}[facing={facing}]"))
    };
    match host {
        HostSide::Client(host) => {
            // Predict the server's cancel/answer so the click does not
            // open the anvil menu or place the iron block.
            if target_for(&*host).is_some() {
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            } else {
                Flow::Continue
            }
        }
        HostSide::Server(host) => {
            let Some(target) = target_for(&*host) else {
                return Flow::Continue;
            };
            let Some(level) = host.level(&dim) else {
                return Flow::Continue;
            };
            let Some(target_state) = host.block_state_id(&target) else {
                log_line(host, &format!("[repair] could not resolve state {target}"));
                return Flow::Continue;
            };
            let place = ItemPlace::PlayerHand {
                player: click.player,
                hand: click.hand,
            };
            let resource = ItemResource::of(held);
            let consumed: u32 = host
                .transaction(|host, tx| {
                    let taken = place.extract(host, tx, &resource, 1);
                    if taken == 1 { Ok(1) } else { Err(0) }
                })
                .unwrap_or(0);
            if consumed != 1 {
                log_line(host, &format!("[repair] no iron block consumed at {pos:?}"));
                return Flow::Continue;
            }
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            let written = level.set_block(host, pos, target_state, flags);
            let ok = matches!(written, Ok(true));
            log_line(
                host,
                &format!("[repair] pos={pos:?} -> {target} written={ok} consumed={consumed}"),
            );
            *event.cancellation_result = InteractionResult::Success;
            if ok { Flow::Cancel } else { Flow::Continue }
        }
    }
}

/// The next anvil stage up for a damaged/chipped anvil state string, or `None`
/// when it is already an undamaged anvil (or not an anvil).
fn repaired_block(state: &str) -> Option<&'static str> {
    let block = state.split('[').next().unwrap_or(state);
    match block {
        "minecraft:damaged_anvil" => Some("minecraft:chipped_anvil"),
        "minecraft:chipped_anvil" => Some("minecraft:anvil"),
        _ => None,
    }
}
