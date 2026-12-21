// The game's hardcoded 0.12 wear chance becomes the configured one, set by the
// wear HEAD immediately before this function body runs.
fn anvil_chance(value: f32) -> f32 {
    let _ = value;
    crate::game::native_configs::ws_config::chance()
}
