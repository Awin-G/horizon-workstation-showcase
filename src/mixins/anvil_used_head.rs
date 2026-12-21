// Anvil wear HEAD: read the configured break chance for the literal modifier
// that follows in the game's `anvil_used`, and skip the roll entirely for a
// rename-only local take when risk_free_anvil_renaming is on (the use sound
// event still plays, as it does when the roll misses).
fn anvil_used_head(
    game: &mut Game<'_>,
    pos: [i32; 3],
    creative: bool,
) -> ::core::ops::ControlFlow<bool> {
    let (chance, risk_free) = crate::game::native_configs::ws_config::wear_settings(&*game);
    crate::game::native_configs::ws_config::set_chance(chance);
    let local_take = game
        .station
        .as_ref()
        .is_some_and(|s| s.kind == Kind::Anvil && s.pos == pos);
    let rename_only = crate::game::native_configs::ws_config::take_rename_only();
    if !creative && risk_free && local_take && rename_only {
        game.level_event_at(1030, pos, 0);
        return ::core::ops::ControlFlow::Break(false);
    }
    ::core::ops::ControlFlow::Continue(())
}
