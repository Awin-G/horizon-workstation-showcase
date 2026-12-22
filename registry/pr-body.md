**Project:** `workstation_showcase` (new native mod)

**File:** https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.2.0/workstation_showcase-0.2.0.hmod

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

- **Release asset:** `workstation_showcase-0.2.0.hmod`, 110247 bytes, SHA-256
  `e2158b1ee64bbd164e024ef96cb26fc5e453bd51043aaf888be17df2725e87e9`, attached to tag `v0.2.0`: https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.2.0/workstation_showcase-0.2.0.hmod
- **0.2.0 supersedes the 0.1.0 release** (0.1.0 remains published for history and is not
  part of the entry). 0.2.0 fixes the defects found in the 0.1.0 QA/review:
  - **Anvil wear settings now apply:** `anvil_break_chance` (default 0.05 instead of
    vanilla's 0.12) and `risk_free_anvil_renaming` (rename-only takes never wear the
    anvil while `risk_free_anvil_renaming = true`; a rename together with a repair or
    enchantment still wears it). Creative takes never wear the anvil; `anvil_rules_enabled
    = false` keeps vanilla wear (0.12, including renames). The rules run on the
    server-side take (singleplayer's integrated server and the same LAN/dedicated server
    path; tested in singleplayer).
  - **Free-rename refund is exact:** `anvil_update` records a ticket per `(player, block)`
    only when it priced a `model.cost == 0` rename-only result at 1 level; `anvil_craft_post`
    refunds only a matching ticket and consumes it. A vanilla rename on a LAN guest or
    dedicated server, a repair/enchant that merely costs 1 level, `free_renames = "never"`,
    or a rename plus a zero-cost repair is no longer refunded; the old
    `xp_cost == 1`/`right.is_none()` heuristics are gone.
  - **Iron-block repair is gated like the rest of the rules:** integrated-server owner
    only (singleplayer/LAN host); a LAN guest or dedicated server gets the vanilla click. A
    client predicts the cancel only when connected to its own integrated server, and
    creative players repair without consuming the iron block (survival still consumes one).
  - **Old entries without `dim` render again:** they are treated as the current
    dimension and render, keep, restore and drop normally; the missing field is filled in
    the next time the entry is stored. Entries that carry another dimension are never
    dropped by the watch.
  - **`menu.info.bookcases` no longer reads 0** on server-side enchanting menus (two new
    HEAD mixins: `magic_bookcases` on `station_changed`, `magic_bookcases_data` on
    `remote_station_data`); offers and clues still come from the server.
  - **Config and session state no longer outlive a world:** `config_unloading` resets the
    loaded config and clears the snapshot/ticket; logging out clears the
    integrated-server flag, pending snapshot, runtime enchantments and ticket. The
    supported-items snapshot is rebuilt on a tags notice even when the signature is
    unchanged (and cleared when the signature becomes empty).
- **Format:** `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c`,
  exact-build-only. The package contains **15 `[[native.mixin]]` patches (patching 14
  functions), 3 `[[native.module]]` injections** (the 0.1.0 package had 11/10/2; 0.2.0
  adds the two bookcases mixins and the anvil-wear `ws_config` module + `lan_anvil_note`/
  `anvil_used_head` mixins) and is rebuilt for each Nightly.
- **Built and checked with `cargo-horizon-mod` at Horizon `c666da0` (Nightly
  2026-12-20):** `cargo horizon-mod check` on the release asset passes and reports the
  package as exact-build-only, unsigned. Checker output:

  ```text
    workstation_showcase 0.2.0 (native-mod, format native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c, for 26.3)
    110247 bytes, SHA-256 e2158b1ee64bbd164e024ef96cb26fc5e453bd51043aaf888be17df2725e87e9, unsigned
    native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
  Nightly compatibility: exact-build-only ([[native.mixin]]). Pinned to Nightly build c666da0ce8ba97d5542e9d321d40f9df10455e29. Rebuild for each Nightly.
  ```

  Note for reviewers: the direct `cargo horizon-mod build` writes the `.hmod` and then
  prints its known
  `uses game-modifying native features ([[native.mixin]]) which are not yet supported by direct cargo horizon-mod build`
  error for a mixin package. The package written is complete; the mixins are compiled by
  the **launcher's native build**, which is the route used for testing.
- **Official launcher 0.2.110 (Nightly `c666da0`):** the 0.2.0 code package (110,172 B at
  `8cce1b7`) was installed into an isolated official launcher home and built by the
  launcher from the source package (`native-c666da0-c803ccee828e`, `left_out: []`, the
  pinned Mixins revision recorded as `horizon_mixins`; `Function replacement: 14 functions
  patched by 15 mixins`), then run in test worlds. The release asset is the build of
  `447548a` (110,247 B, SHA-256 `e2158b1e…`): it differs from the native-built package
  only in the embedded README (the docs-only commits `61b5f64`/`447548a`; code and tests
  unchanged); it was checked locally with `cargo horizon-mod build`/`check`, and the
  downloaded release asset's SHA-256 matched. An independent QA pass verified: wear A–F;
  P1-1 exact refunds (a–e, including
  `free_renames = "never"` and cost-1 merges not refunded); P1-2 survival/creative/empty
  hand/non-anvil; old-save entries without `dim` (render, restore, close/reopen, break
  drop, cross-dimension isolation); `menu.info.bookcases` 0/2/4 and unchanged offers on
  reopen; re-roll; keep/restore/drop on all three stations; anvil cost 22;
  `anvil_rules_enabled = false` cost 66/39; plus round-3/0.1.0 regression checks.
  `add-github` was not re-run for 0.2.0.
- **0.2.110 and not 0.2.111:** the current official launcher 0.2.111 cannot
  native-build mods that contain mixins yet
  ([horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626):
  its released tool list does not pin the Mixins revision this package pins,
  `4b21053b491513f3991272cca1898e39889de06c`). The same package should build on 0.2.111
  once the list includes it or the issue is fixed.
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
  client; the anvil rules are hooks on both sides. LAN guests and dedicated servers skip
  the anvil bonus rules/refund/iron-block repair (see below); LAN play was not re-run in
  the 0.2.0 QA.
- **CI:** `.github/workflows/ci.yml` runs fmt, clippy, **19 tests**, the official build
  (accepting only the known mixin-packaging error above and requiring the `.hmod` to
  exist) and `cargo horizon-mod check` on the package; Actions CI #6 on `main` passed.

### Known limits (not blockers; for reviewers)

- **The anvil bonus rules, the free-rename refund and iron-block repair run for the
  integrated server's owner only** (singleplayer, and by the same owner check a LAN
  host; LAN play was not tested in the test sessions). They rely on the enchantment
  registry facts read through the client host API (`host.enchantments()`,
  `host.enchantment_supports`); LAN guests are not the integrated server's owner, and a
  dedicated server has no client snapshot, so all of these rules are skipped there and
  the anvil behaves as vanilla (including an iron block click and a rename costing 1
  level). A client predicts the iron-block repair cancel only when connected to its own
  integrated server. The kept/restored items and the world display do not depend on
  those facts.
- **Anvil wear scope:** the configured break chance and risk-free renames run on the
  server side of the take (singleplayer's integrated server and the same LAN/dedicated
  server path; tested in singleplayer, LAN guests and dedicated servers were not run).
  "Rename-only" means no right input and a changed or cleared custom name; a rename done
  together with a repair or enchantment still uses `anvil_break_chance`. A remote
  client's own wear prediction is not changed (the server's block update corrects it).
- **Data-pack changes and the anvil facts:** the snapshot is rebuilt whenever a tags
  update arrives (joining a server, `/reload`), so a remote client sees item-tag changes
  that alter `enchantment_supports`. In singleplayer, Horizon's client-side
  `enchantment_supports` reads the prepared base resources (and `/reload` does not
  resync data-driven enchantment definitions to the client), so a world data pack that
  changes an enchantment's `supported_items` is not reflected in the mod's cost model
  even after `/reload` or reopening the world; vanilla's result follows the server's
  registry. This is an engine/API limit, not a cached-table bug.
- **Pre-existing rename-box issue (not fixed in 0.2.0):** an item whose custom name
  already contains literal `§` formatting codes can have that name rewritten when it is
  put back into the anvil with the rename box's prefilled text (for example
  `钻石剑Foo§a` → `钻石剑Fooa`). The rename path is unchanged from 0.1.0; it is recorded
  for a later fix.
- **Easy Magic has no settings in this mod:** the re-roll price (1 lapis + 5 XP, free in
  creative), the lenient bookshelf rule and the chiseled-bookshelf rule are fixed at
  upstream Easy Magic's defaults. Upstream Easy Magic 26.3 has its own configuration;
  this mod does not expose it. Hoppers and comparators do not interact with the kept
  items; the full enchantment hint list is not available.
- **Modded bookshelf providers:** the lenient rule counts the vanilla ring using the
  intermediate block's full collision shape and replaces vanilla's
  `#minecraft:enchantment_power_transmitter` test; it also replaces
  `getEnchantPowerBonus`, so modded blocks with a non-1 power bonus or a custom
  transmitter tag are not honoured by the lenient ring.
- **`menu.info.bookcases`:** now reports the local shelf power for server-side
  enchanting menus as well (singleplayer included). On a LAN guest it is the guest
  client's own count while the offers come from the host; because the Easy Magic rules
  are fixed defaults, the two currently agree. Offers and clues are still the server's.
- **Bookshelf power is uncapped in the count:** the ring/chiseled count can exceed 15,
  while vanilla caps the bookshelf power used for offers at 15 (level costs can still go
  higher).
- **Free rename edge:** a free rename shows cost 1 level and is refunded after the
  operation, so at 0 levels the anvil cannot take the result (net cost is still 0
  levels). The refund is tied to the exact free-rename operation the mod priced; a
  vanilla rename on a LAN guest or dedicated server, or an operation whose price merely
  happens to be 1 level, is not refunded.
- **Dropping on `/setblock` or explosions** is handled by a tick-based watch: it runs
  once the chunk is loaded and a player ticks, so a removed block's items may drop on the
  next tick rather than instantly. Unloaded chunks keep their entries until loaded.
- **Dimension switching while a station is open:** if a screen is still open when the
  player changes dimension, the items go back to the inventory and the station is
  cleared — nothing is lost or duplicated. Normal closing/reopening and restarts pass.
- **Not tested:** LAN guests/multiplayer concurrency (keeping, restoring, re-rolling and
  anvil rules as a guest), dedicated servers, spectator clicks on the re-roll button,
  same-tick races between re-roll or iron-block repair and `/setblock`/breaking,
  `/fill` replacement, explosion-caused removal, other window sizes/fullscreen,
  `config_unloading` with a bad/missing `serverconfig/`, a portable anvil, and running
  together with `toocheap`/`bebpm` or other mixin mods. Taking a result from a
  `damaged_anvil` and chunk unload/reload were covered by the 0.1.0 QA.
- **No model animation:** items are item models, not animated block models; there are no
  stack-count overlays or hopper/comparator integration.
- **Enchanting level deduction is vanilla** (`button + 1` levels and lapis), not a
  defect of this mod.

### Status update (2026-12-21T16:48Z)

0.2.0 is published: `main` moved to `447548a`, tag and release `v0.2.0` carry
`workstation_showcase-0.2.0.hmod` (110,247 bytes, SHA-256 `e2158b1e…`). This PR body and
the entry `mods/workstation_showcase.toml` now describe 0.2.0. Editing the body triggers
the `stage` workflow; the `staging` release has room (about 623/900 files), so the new
asset should be staged automatically. `check` must be approved by a maintainer after
`stage` succeeds; its "Download its files" step reads the package from the project's
release (`<id>-<version>`, i.e. the registry's own release after publishing) or from
`staging` — for an unpublished entry that means the staged copy. Please approve the new
`check` run once staging completes. 0.1.0's release/tag remain for history and are not
part of the entry.
