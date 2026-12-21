**Project:** `workstation_showcase` (new native mod)

**File:** https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.1.0/workstation_showcase-0.1.0.hmod

New project entry `mods/workstation_showcase.toml` and icon `icons/workstation_showcase.png`.

- [x] I made it, or I am allowed to publish it, under the licence the entry names.
- [x] If it ports or translates another mod, the original's licence allows it (or its authors agreed), and my page credits and links the original.
- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.
- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author or publisher and responsible for it; the Horizon project is not.
- [x] The `source` link has the code this file was built from.
- [x] I ran `cargo horizon-mod check <file>` and it passed.

### Port / licence note (second box)

Workstation Showcase is a merged, independent implementation of behaviour from three
MPL-2.0 mods by **Fuzs** — [Visual Workbench](https://github.com/Fuzss/visual-workbench),
[Easy Magic](https://github.com/Fuzss/easymagic) and
[Easy Anvils](https://github.com/Fuzss/easy-anvils) — and it adapts code and the re-roll
button sprites from **lavoide**'s [Easy Magic 0.4.2 native/mixins port](https://github.com/lavoide/horizon-ports/tree/main/easymagic)
(MPL-2.0). MPL-2.0 permits this. The three originals and the port are credited and linked
in the registry description, the repository README, `NOTICE` and here. No upstream
source files from the Fuzs mods were copied verbatim; the adapted part is limited to the
re-roll button/lenient bookshelf helpers and `src/client.rs`, as listed in `NOTICE`.

### Details

- **Release asset:** `workstation_showcase-0.1.0.hmod`, 95545 bytes, SHA-256
  `6f7bc48a696e59c24da50369379b42dc4ac0f2cccad15ca872bbd10d16dd72e5`, attached to tag `v0.1.0`: https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.1.0/workstation_showcase-0.1.0.hmod
- **Format:** `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c`,
  exact-build-only (the package contains 11 `[[native.mixin]]` patches and 2
  `[[native.module]]` injections; rebuilt for each Nightly).
- **Built and checked with `cargo-horizon-mod` at Horizon `c666da0` (Nightly
  2026-12-20):** `cargo horizon-mod check target/horizon-mod/workstation_showcase.hmod`
  passes and reports the package as exact-build-only, unsigned. Checker output:

  ```text
    workstation_showcase 0.1.0 (native-mod, format native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c, for 26.3)
    95545 bytes, SHA-256 6f7bc48a696e59c24da50369379b42dc4ac0f2cccad15ca872bbd10d16dd72e5, unsigned
    native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
  Nightly compatibility: exact-build-only ([[native.mixin]]). Pinned to Nightly build c666da0ce8ba97d5542e9d321d40f9df10455e29. Rebuild for each Nightly.
  ```

  Note for reviewers: the direct `cargo horizon-mod build` writes the `.hmod` and then
  prints its known
  `uses game-modifying native features ([[native.mixin]]) which are not yet supported by direct cargo horizon-mod build`
  error for a mixin package. The package written is complete (the `.hmod` above is that
  file); the mixins are compiled by the **launcher's native build**, which is the route
  used for testing.
- **Official launcher 0.2.110 (Nightly `c666da0`):** staged into an isolated official
  launcher home, validated and native-built by the launcher from the source package
  (`native-c666da0-584d578a6ef4`, `left_out: []`, the pinned Mixins revision recorded as
  `horizon_mixins`, 11 mixins patching 10 functions applied / `libhorizon_patch.so`
  present), and run in a test world. Official-build evidence in `screenshots/` (`06`,
  `08`, `09`, `11`–`14`): the crafting table keeping its 3×3 grid across close/reopen
  (`06`), the three stations displayed in the world (`14`), the anvil cost rule at 22
  levels (`09`) and back to vanilla 66 with the rules disabled (`11`), the enchanting
  screen with the re-roll button and tooltip (`08`) and bookshelves (`13`), and a broken
  station dropping its kept items (`12`). The remaining captures (`01`–`05`, `07`, `10`)
  are from the local development build (Horizon `7da7e25c`) — same source, one SDK
  generation earlier; `10` is the empty-after-break view. A free rename (`&a` formatting
  code) was verified in the local run log, but has no screenshot in `screenshots/`. The
  capture used the launcher's staged-source path; after
  the release was published, `mods add-github
  https://github.com/Awin-G/horizon-workstation-showcase` with launcher 0.2.110 installed
  the release asset (SHA-256 matched) and `native-build` produced
  `native-c666da0-a59df28c79de` (`left_out: []`, route prebuilt).
- **Why 0.2.110 and not 0.2.111:** the current official launcher 0.2.111 cannot
  native-build mods that contain mixins yet
  ([horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626):
  its released tool list does not pin the Mixins revision this package pins,
  `4b21053b491513f3991272cca1898e39889de06c`). The same package should build on 0.2.111 once the list includes it or the
  issue is fixed; nothing in the mod itself is version-specific beyond the pins.
- **Source:** <https://github.com/Awin-G/horizon-workstation-showcase> (MPL-2.0;
  `LICENSE`, `NOTICE`).
- **Licence and credits:** Workstation Showcase code MPL-2.0 (Awin-G). Behaviour
  references: Visual Workbench, Easy Magic, Easy Anvils by Fuzs (MPL-2.0); Easy Magic
  0.4.2 native/mixins port by lavoide (MPL-2.0), whose re-roll button/sprites and
  lenient/chiseled bookshelf helpers are adapted. `NOTICE` lists the details. The
  registry `authors` lists Awin-G, Fuzs and lavoide; the owner/publisher is Awin-G.
- **No Mojang data:** the package bundles no recipes, enchantment tables, models,
  textures, language files or other game data. The anvil cost model reads enchantment
  facts (maximum level, anvil cost, supported item ids) from the running game through
  Horizon's host API at runtime, and compatibility from the engine's own check.
- **Compatibility:** **do not enable together with `easymagic`** — both keep/restore the
  enchanting table and both add the re-roll button on the same hooks; enable only one.
  `toocheap` (anvil cost cap) and `bebpm` (bookshelf reach) overlap in features; they
  can coexist in principle but were not tested together — keep one mod responsible for
  each area. No conflict is declared with hook-only mods (for example Silly Moves).
- **Client and server:** `side = "both"`. The chunk attachment holds the kept items and
  is synced to clients that see the chunk; the rendering and menu hooks run on the
  client; the anvil rules are hooks on both sides. LAN play was not tested; LAN guests and
  dedicated servers skip the anvil bonus rules (see below).
- **CI:** `.github/workflows/ci.yml` runs fmt, clippy, tests, the official build
  (accepting only the known mixin-packaging error above and requiring the `.hmod` to
  exist) and `cargo horizon-mod check` on the package.
- **Release-page note:** the `v0.1.0` release body was generated from an earlier
  CHANGELOG draft and still says "12 mixin patches"; the package has 11 mixins patching
  10 functions (see `horizon-mod.toml` and the checker output above), and `CHANGELOG.md`
  on `main` now has the corrected wording. Only the release page text is stale — the
  asset and the entry are correct.
- **Further checks on the release asset (isolated official 0.2.110 home):** all three
  stations kept/restored and survived quit and restart; `/setblock air` and `/setblock
  stone` replacement dropped the kept items (the derived result slot is not stored,
  dropped or duplicated, and is recomputed on reopen); the anvil kept its entries when
  replaced by `damaged_anvil`/`chipped_anvil`; same-coordinate entries in the Overworld
  and Nether stayed separate; chunk unload/reload restored entries; an entry from an
  early prototype without `dim` was kept, restored and dropped but not rendered until
  stored again; taking a result from a `damaged_anvil` worked (cost 22, levels 63→41);
  re-roll disabled states (no lapis, 2 XP < 5, no offer) made no change; iron blocks
  repaired chipped/damaged anvils; six books in a chiseled bookshelf facing the table
  added +2 power. No loss, duplication, panic or error was observed. These notes are
  from a local review run; not every case has a screenshot in `screenshots/`.

### Known limits (not blockers; for reviewers)

- The anvil bonus rules (Too Expensive cap, cost model, free renames, `&` codes,
  iron-block repair) run for the **integrated server's owner** only: singleplayer, and
  by the same owner check a LAN host (LAN play was not tested). They read enchantment
  facts from the game's registry through the client host API (`host.enchantments()`,
  `host.enchantment_supports`); LAN guests are not the owner and a dedicated server has
  no client snapshot, so for them the rules are skipped and the anvil stays vanilla.
  Keeping/restoring/display/drops are unaffected.
- `anvil_break_chance` and `risk_free_anvil_renaming` are accepted in the config but not
  applied yet (they need a native mixin); anvil wear follows vanilla.
- No settings for the Easy Magic part (re-roll costs 1 lapis + 5 XP, free in creative;
  lenient/chiseled shelf rules fixed); no hopper/comparator integration; the full
  enchantment hint list is not available; `menu.info.bookcases` in the enchanting screen
  reads 0 even though the server-side power applies.
- Bookshelf count is not capped at 15 (vanilla caps the cost level at 15).
- A free rename shows 1 level and refunds it afterwards, so at 0 levels the anvil cannot
  take the result.
- Old entries without the `dim` field (early prototypes) are not rendered; keeping,
  restoring and dropping still work. Opening and closing that station once writes the
  current dimension, after which the entry renders normally.
- Not tested: LAN guests/multiplayer concurrency, spectator clicks on the re-roll button,
  same-tick races with `/setblock` or breaking, explosions or `/fill` replacing a
  station, more than 15 bookshelves, other window sizes, and `toocheap`/`bebpm`/other
  mixin mods together. (Taking a result from a damaged anvil and chunk unload/reload
  were checked on the release asset, as listed above.)
- Enchanting's `button + 1` level and lapis deduction is vanilla behaviour, not a defect.
