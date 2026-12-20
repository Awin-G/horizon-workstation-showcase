// The enchanting power around a table, with lenient bookshelves: a shelf two
// blocks out counts unless the block half way is a full block.
fn magic_power(game: &Game<'_>, pos: [i32; 3]) -> core::ops::ControlFlow<i32> {
    core::ops::ControlFlow::Break(crate::game::stations::magic_client::power(game, pos))
}
