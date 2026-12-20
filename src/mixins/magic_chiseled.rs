// The power count above, plus a third of the books in chiseled bookshelves
// facing the table.
fn magic_chiseled(value: i32, game: &Game<'_>, pos: [i32; 3]) -> i32 {
    value + crate::game::stations::magic_client::chiseled_power(game, pos)
}
