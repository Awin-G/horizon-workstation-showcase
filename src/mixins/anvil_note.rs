// Note whether the local combine about to take its result is a rename-only
// anvil operation, for risk_free_anvil_renaming. Cleared for every other
// path so no stale flag reaches a later take.
fn anvil_note(game: &mut Game<'_>, menu: &horizon_client::menu::Menu, predicting: bool) {
    let anvil_take =
        !predicting && menu.combined && game.station.as_ref().is_some_and(|s| s.kind == Kind::Anvil);
    crate::game::native_configs::ws_config::note_rename_only(
        anvil_take && menu.anvil.only_renaming,
    );
}
