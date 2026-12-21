// Support module injected as `crate::game::native_configs::ws_config`.
//
// The anvil wear override runs inside the game crate (a mixin in
// `stations.rs`) and cannot call the mod's hooks. It reads the two wear keys
// from the server config text the game has already loaded and hot-reloads
// (`native_configs.rs`); that is the same text the mod's `config_reloading`
// hook receives, so editing the file while a world is open is picked up the
// next time the game reads it.
use super::Game;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const MOD_ID: &str = "workstation_showcase";

/// Whether the local combine about to take its result is a rename-only
/// operation; read and cleared by the wear override.
static RENAME_ONLY: AtomicBool = AtomicBool::new(false);

/// The break chance handed from the wear HEAD to the `0.12` literal modifier.
static CHANCE: AtomicU32 = AtomicU32::new(0.05f32.to_bits());

pub(crate) fn set_chance(chance: f32) {
    CHANCE.store(chance.to_bits(), Ordering::Relaxed);
}

pub(crate) fn chance() -> f32 {
    f32::from_bits(CHANCE.load(Ordering::Relaxed))
}

pub(crate) fn note_rename_only(only: bool) {
    RENAME_ONLY.store(only, Ordering::Relaxed);
}

/// Takes the rename-only flag, leaving it clear for the next combine.
pub(crate) fn take_rename_only() -> bool {
    RENAME_ONLY.swap(false, Ordering::Relaxed)
}

/// `anvil_rules_enabled`, `anvil_break_chance` and `risk_free_anvil_renaming`
/// from the loaded server config: vanilla (0.12, never risk-free) when the
/// rules are disabled or no config is loaded yet, the Easy Anvils defaults
/// otherwise.
pub(crate) fn wear_settings(game: &Game<'_>) -> (f32, bool) {
    let mut enabled = true;
    let mut chance = 0.05f32;
    let mut risk_free = true;
    for tracked in &game.native_configs.files {
        let config = &tracked.config;
        if config.mod_id != MOD_ID || config.kind != mod_api::ConfigKind::Server {
            continue;
        }
        for line in config.text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim().trim_matches('"');
            match key.trim() {
                "anvil_rules_enabled" => enabled = value != "false",
                "anvil_break_chance" => {
                    if let Ok(v) = value.parse::<f32>()
                        && v.is_finite()
                    {
                        chance = v.clamp(0.0, 1.0);
                    }
                }
                "risk_free_anvil_renaming" => risk_free = value != "false",
                _ => {}
            }
        }
    }
    if enabled {
        (chance, risk_free)
    } else {
        (0.12, false)
    }
}
