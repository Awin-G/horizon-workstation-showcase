# Changelog

All notable changes to **Workstation Showcase** (`workstation_showcase`) are recorded
here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
versions follow the mod's own `0.x` numbering.

## 0.2.0 — in development

### Added

- **Anvil wear settings now apply:** `anvil_break_chance` (default 0.05 instead of
  vanilla's 0.12) and `risk_free_anvil_renaming` (rename-only takes never wear the
  anvil). The server-side take of the singleplayer integrated server and the LAN /
  dedicated server path use the configured chance; `anvil_rules_enabled = false` keeps
  vanilla wear (0.12, including renames). Creative takes never wear the anvil. The two
  config keys were accepted but had no effect since 0.1.0.

## 0.1.0 — 2026-12-21

First public release: an MPL-2.0 native mod for Horizon 26.3 that keeps and displays the
items left on the vanilla crafting table, anvil and enchanting table, with the Easy
Anvils rules and the Easy Magic re-roll/bookshelf extras merged in.

### Added

- **Kept items on the three vanilla stations.** Closing a station's screen stores its
  input slots in a synced per-chunk attachment and clears them; reopening restores them
  with their components intact and lets vanilla recompute the result, cost and offers
  (the enchanting seed is kept, so offers and clues match). Works for the crafting table
  (3×3), all three anvil variants (two inputs) and the enchanting table (item + lapis).
- **World display.** Kept items are drawn on the blocks for every client that sees the
  chunk: workbench 3×3 and anvil inputs as slowly spinning, gently bobbing dropped-item
  style models resting on the tabletop with a fixed world orientation; the enchanting
  table's item and lapis float higher, are larger, and orbit the tabletop centre half a
  turn apart (about 0.7 rad/s); the crafting/anvil result floats above the block centre
  while it exists. Lighting and the enchantment glint come from the game.
- **Drops on removal.** Mining, explosions and `/setblock`/`/fill` replacements drop the
  kept inputs at the block's position; the block itself follows vanilla drop rules.
  Empty stations never create entries; taking the result empties the station.
- **Persistence and isolation.** Data lives in the chunk attachment
  `workstation_showcase:showcase` (saved with the chunk, synced to clients); per-block
  entries carry their dimension; relogging/restarting restores everything.
- **Easy Anvils rules** (native hooks, hot-reloaded `config/workstation_showcase-server.toml`
  with a per-world `serverconfig/` override): lift the "Too Expensive!" cap
  (`too_expensive_limit = -1`), limited prior-work penalty (`prior_work_penalty = "limited"`,
  cap 4), configurable rename/repair costs, free renaming for all items (cost 1 refunded,
  net 0), `&` formatting codes to `§`, iron-block repair of damaged/chipped anvils, and a
  master switch that turns every anvil hook back to vanilla.
- **Easy Magic extras:** the re-roll button on the enchanting screen (1 lapis + 5
  experience points, free in creative; new seed and offers; disabled with a clear tooltip
  when there is no offer, no lapis or too little experience), lenient bookshelves (a
  shelf two blocks out counts unless the block between is a full block), and facing
  chiseled bookshelves adding one power per three books.
- **Original icon**, README, NOTICE, CHANGELOG, screenshots, registry kit and a
  GitHub Actions CI workflow.

### Changed

- **Built for the official Horizon toolchain:** `horizon-mod.toml` now pins
  `game = "26.3"`, `horizon = "c666da0ce8ba97d5542e9d321d40f9df10455e29"` and
  `mixins = "4b21053b491513f3991272cca1898e39889de06c"`; `Cargo.toml` depends on the SDK
  `horizon-mod-api` under `.horizon/sdk/` fetched by `cargo horizon-mod`. The package is
  exact-build-only (mixins) and carries `LICENSE`, `NOTICE` and `README.md`.
- **No bundled enchantment data table.** The anvil cost model now reads enchantment
  maximum level, anvil cost and supported items from the running game through the host
  API (`host.enchantments()`, `host.enchantment_supports`, `host.enchantments_compatible`)
  at runtime instead of using a generated static table; no Minecraft data tables, JSON
  data or generated enchantment lists are packaged or committed.
- **Dependency-free:** no external crates beyond the SDK API; one license/notice set.
- **Three development prototypes merged:** the archived Visual Workbench, Easy Magic and
  Easy Anvils replications are superseded by this single mod, which works on the vanilla
  blocks (no custom block, no block entity, no conversion recipe). The archived projects
  remain in the workspace archive for reference only and are not part of this package.

### Verified

- **Package and checker.** `cargo horizon-mod build` writes
  `target/horizon-mod/workstation_showcase.hmod` (the direct builder then reports its
  known "game-modifying native features ... not yet supported by direct build" error for
  mixin packages; the package is complete); the official `cargo-horizon-mod` at Horizon
  `c666da0` checks it as
  `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c`,
  exact-build-only. Release asset size and SHA-256 are on the release page and in
  `registry/mods/workstation_showcase.toml.txt`.
- **Official launcher 0.2.110, Nightly `c666da0`.** Staged into an isolated official
  launcher home, validated and native-built by the launcher (a `native-c666da0-...`
  version with the pinned Mixins revision recorded as `horizon_mixins`, 11 mixins patching 10 functions
  applied and `left_out: []`), and run in a test world. The official-build
  evidence covers the crafting table keeping its grid across close/reopen, the three
  stations displayed in the world, the anvil cost rule at 22 levels and back to 66 with
  the rules disabled, the enchanting screen with the re-roll button and its tooltip and
  with bookshelves, and a broken station dropping its kept items (`screenshots/`). A
  free rename was checked in the earlier local acceptance run; there is no rename
  screenshot in `screenshots/`. The official launcher 0.2.111 currently cannot native-build mixin
  mods ([horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626));
  the same package is expected to work on 0.2.111 once its tool list pins the
  `4b21053b491513f3991272cca1898e39889de06c` mixins revision.
- **Development build at local Horizon `7da7e25c`** (same features, one SDK generation
  earlier): full behavioural acceptance of keeping, restoring and dropping on all three
  stations; persistence across relog/restart; the third-round rendering (floating/
  spinning workbench and anvil items, higher orbiting enchanting items, the result
  display and its removal when taken); the Easy Anvils matrix (22 vs 66 levels, hot
  reload, free rename, `&` codes, iron-block repair); and the Easy Magic matrix
  (re-roll button states, payment/level drop, seed/offer changes, 0–15 power table,
  lenient and chiseled bookshelves). Evidence is summarised in the repository
  `screenshots/` and the local acceptance notes.
- **No unit tests** in the crate at 0.1.0; behaviour is covered by the in-game evidence.

### Known issues and limits

- `anvil_break_chance` and `risk_free_anvil_renaming` are accepted in the config but
  **not applied** (the anvil wear roll and risk-free renames need a native mixin that was
  not written). Anvil wear follows vanilla.
- **The anvil bonus rules run for the integrated server's owner only** (singleplayer;
  the same owner check also covers a LAN host, though LAN play was not tested). They read
  enchantment facts from the game's registry through the client host API; LAN guests are
  not the owner and a dedicated server has no client snapshot, so the rules are skipped
  there and the anvil keeps vanilla costs and results. The kept items, restoration,
  display and drops do not depend on the registry facts.
- **No Easy Magic settings:** re-roll cost (1 lapis + 5 XP, free in creative), lenient
  and chiseled bookshelf rules are fixed; no hopper/comparator integration; no full
  enchantment hint list.
- **`menu.info.bookcases` reads 0** in the enchanting screen; the server-side power is
  applied (verified through costs/clues) but that informational field is not written back
  to the client menu.
- **Bookshelf count is not capped at 15** (vanilla caps the cost level at 15); 15 and 30
  valid shelves give the same offers.
- **Free rename at 0 levels:** the cost is shown as 1 level and refunded after the craft,
  so at 0 levels the anvil cannot take the result; the net cost is still 0.
- **Old entries:** entries without the `dim` field (early prototypes) are not rendered,
  though keeping/restoring/dropping still work; entries without `result` are fine. No
  old prototype attachments are read or migrated.
- **Removal timing:** `/setblock`/explosion removals are detected by a watch on the next
  tick once the chunk is loaded and a player ticks; unloaded chunks keep entries until
  loaded.
- **Cross-dimension boundary:** if a station screen is open while changing dimension,
  the items go back to the inventory and the station is cleared (no loss or duplication);
  normal close/reopen and restarts pass.
- **Not tested:** LAN guests/multiplayer concurrency (keep/restore/re-roll/anvil rules),
  spectator clicks on the re-roll button, same-tick races between re-roll or iron-block
  repair and `/setblock`/breaking, taking a result from a `damaged_anvil`, other window
  sizes/fullscreen, cross-chunk unload, and running together with `toocheap`/`bebpm` or
  other mixin mods.
- **Enchanting level deduction** (`button + 1` levels and lapis) is vanilla behaviour
  and not a defect of this mod.
- **Incompatible with `easymagic`:** both keep/restore the enchanting table and both add
  the re-roll button on the same engine hooks; enable only one. `toocheap` (anvil cap)
  and `bebpm` (bookshelf reach) overlap in features; they can coexist in principle but
  were not tested together — keep one mod responsible for each area.

### Compatibility

- Horizon 26.3 native API 0.2, both sides, pinned to `c666da0` with Mixins `4b21053b491513f3991272cca1898e39889de06c`
  (exact-build-only: rebuilt for each Nightly). The launcher's native build compiles the
  mixins; the direct `cargo horizon-mod build` does not (see Building in the README).
- Do not enable together with `easymagic`. `toocheap` and `bebpm` overlap and are
  untested together. Other mods using mixins on the same engine functions may conflict;
  hook-only mods (for example Silly Moves) are not expected to.
- No new blocks, items, models, textures or language files; resource packs, shaders and
  content mods are unaffected.

### Files

- Package: `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `src/` (`lib.rs`, `server.rs`,
  `client.rs`, `anvil_rules.rs`, `mixins/*.rs`), `LICENSE`, `NOTICE`, `README.md`.
  Repository additions: `CHANGELOG.md`, `icon.png`, `screenshots/`, `registry/`,
  `.github/workflows/ci.yml`.
- Licence: MPL-2.0 (Workstation Showcase implementation). Behaviour references and
  adapted code: Fuzs' Visual Workbench, Easy Magic and Easy Anvils (MPL-2.0); lavoide's
  Easy Magic 0.4.2 native/mixins port (MPL-2.0); see `NOTICE`. No Mojang code, assets or
  data.
