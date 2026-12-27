# Changelog

All notable changes to **Workstation Showcase** (`workstation_showcase`) are recorded
here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
versions follow the mod's own `0.x` numbering.

## 0.4.1 — 2026-12-28

Compatibility release for **Minecraft 26.4.1**: re-cut to Horizon Nightly
2026-12-27 `050b304` (`050b30414bdb49c022cc73e0bcdee6af25f6ea6a`) with Horizon
Mixins `4b21053b491513f3991272cca1898e39889de06c` and `game = "26.4.1"`. There are
**no source or behaviour changes**: `src/` is identical to 0.4.0. 0.4.0, 0.3.0 and
0.2.0 remain published for Horizon 26.3 Nightly `c666da0`.

### Why

- Horizon's current Nightly (2026-12-27 `050b304`) targets **Minecraft 26.4.1**, a
  different game version from 0.4.0's 26.3; the launcher leaves a 26.3 package out of a
  26.4.1 native build ("Made for the Dec 27 update only … different Minecraft
  version").
- The current releases list no longer pins `horizon@c666da0` as a **build source**;
  launcher 0.2.139's `native-build` refuses 0.4.0 with "horizon@c666da0… is a source
  Horizon's releases list doesn't pin…". (0.4.0 was native-buildable on launcher
  0.2.112 while that source pin was live.)

### Changed

- `horizon-mod.toml`: `version = "0.4.1"`, `[native] game = "26.4.1"`,
  `horizon = "050b30414bdb49c022cc73e0bcdee6af25f6ea6a"`; `mixins` stays
  `4b21053b491513f3991272cca1898e39889de06c`. `Cargo.toml` version and `Cargo.lock`
  moved with it.
- README/CHANGELOG/registry: current version, pins and verification updated; the
  0.4.0 and earlier sections stay as history.

### Verification (0.4.1)

- **Package and checker.** `cargo horizon-mod build` with the 050b304 SDK writes
  `target/horizon-mod/workstation_showcase.hmod` as version `0.4.1` (with the known
  direct-builder message for `[[native.mixin]]` packages after writing the package);
  `cargo horizon-mod check` reports
  `native-1/050b30414bdb49c022cc73e0bcdee6af25f6ea6a/4b21053b491513f3991272cca1898e39889de06c`,
  for 26.4.1, exact-build-only; 19 mixins, 3 modules. Unit tests: 24 passed;
  `cargo fmt -- --check` and `cargo clippy --all-targets -- -D warnings` clean.
- **Launcher 0.2.139, Nightly 2026-12-27 `050b304` (fresh isolated environment,
  2026-12-28).** Installing the 0.4.1 package and running `native-build
  --trust-native-code` on the 26.4.1 instance produced `route: prebuilt`,
  `left_out: []`, 19 mixins patching 17 functions, 3 modules, and a `native-050b304-…`
  build (25 s, tools/source already cached; first build ~80 s).
- **In-game regression QA on 26.4.1** (independent, isolated world; see below):
  Independent in-game regression QA on the same `src/` (candidate version string
`0.5.0`; only version strings differ from the 0.4.1 release), isolated world
`r14wsqa`, official launcher 0.2.139 / Nightly `050b304`: **PASS, no P0/P1, no
crash/panic/mod errors, no obvious rendering errors**. PASS items: three-station
keep/restore/display/drop (workbench result + item conservation, anvil two inputs
and enchantment components, enchanting item+lapis+seed/offer consistency, break
drops, persistence across relaunch); free rename `&aQA` → `钻石剑§aQA` with 1-level
refund; `§` name preservation and halved enchanted-book cost 2→1; iron-block
right-click repair damaged→chipped→anvil (1 iron block per stage); Easy Magic
re-roll (1 lapis + 5 XP, seed/costs change), `lenient_bookshelves` 4→3, chiseled
`FACING/ALL/NONE` 4/5/2, `reroll_enchantments=false` hidden + click ignored,
catalyst/XP 2/10 and 0/0 hot reload; `anvil_rules_enabled` hot reload; `/reload`;
default config regeneration byte-identical; old 0.3.0 config with unknown keys.
Not re-run: prior-work penalty sequence, `too_expensive_limit`, anvil wear /
risk-free rename, material/item combine, data-pack tag + `/reload` facts bridge
(#25930), world-level `serverconfig/`, LAN/dedicated, old `dim` migration,
`toocheap`/`bebpm` coexistence (0.4.0 evidence applies; `src/` unchanged).
- **Release asset.** `workstation_showcase-0.4.1.hmod`, built by the release workflow
  from tag `v0.4.1`; its size and SHA-256 are recorded on the release page and in the
  registry entry (the README inside the package cannot quote its own hash). The asset
  was compared byte-for-byte with the local build of that tag; CI (checks) and Release
  (asset) succeeded.
- **Not re-run in 0.4.1:** LAN/dedicated-server paths and other 0.4.0 items marked
  untested; the 0.4.0 LAN results remain in that section. Because `src/` is unchanged,
  the 0.4.0 behaviour evidence still applies to 0.4.1, and the 26.4.1 QA re-checked
  the singleplayer features listed in the README.

## 0.4.0 — 2026-12-22

Easy Magic configuration: the re-roll toggle and its lapis/XP price plus the two
bookshelf rules now live in the existing `workstation_showcase-server.toml`. Every
default equals the upstream Easy Magic default and the 0.3.0 behaviour, so an existing
config or a default install behaves exactly as before. The 0.1.0–0.3.0 release assets
and notes are unchanged and are not re-issued.

### Added

- **Five Easy Magic server-config keys** (flat in `workstation_showcase-server.toml`,
  names matching upstream, hot-reloaded with the rest of the file, unknown keys ignored,
  missing keys = defaults, old 0.3.0 files keep working):
  - `reroll_enchantments = true`: `false` hides the re-roll button, ignores its click on
    the client and makes the server refuse button 4 on the enchanting menu without
    changing the seed, lapis, levels, offers or clues.
  - `reroll_catalyst_cost = 1` (0–64, clamped): lapis per re-roll; `0` needs no lapis.
  - `reroll_experience_points_cost = 5` (minimum 0, clamped): experience points per
    re-roll; `0` costs no points. The button, tooltip, affordability check and payment
    all use the same configured values.
  - `lenient_bookshelves = true`: `false` uses the engine's vanilla bookshelf count
    (`#minecraft:enchantment_power_transmitter` + enchant-power bonus) instead of the
    lenient ring; the server count and the client count share the setting.
  - `chiseled_bookshelf_enchanting_power = "FACING"`: `NONE` (vanilla), `FACING` (shelf
    faces the table) or `ALL` (any facing); shared by the server count and the client
    count, with the middle-block check following `lenient_bookshelves`.
- **`easy_magic()` accessor and `EasyMagic::reroll_affordable`** in the mod crate; the
  injected `magic_client` and `workshow` modules read them each draw/click/re-roll/count,
  so a singleplayer/LAN-host config change applies to both sides without a restart.
  `anvil_rules_enabled` remains anvil-only and does not switch Easy Magic off.
- **Zero-cost UI:** a zero lapis/XP cost is omitted from the button orbs and the tooltip;
  a non-zero lapis cost uses the `%s Lapis Lazuli` form when it is not 1.
- **Two unit tests** (`23` total): `easy_magic_config_defaults_old_files_and_ranges`
  (defaults, old/empty files, flat and sectioned keys, unknown keys, invalid/repeated
  values, clamps, enum spellings) and
  `reroll_affordability_covers_zero_cost_and_disabled` (catalyst 0/1/2, XP 0/5/10,
  creative, both zero, disabled). The existing 21 tests still pass.
- **README:** Easy Magic config table, default/range/enum semantics, `lenient=false`
  vanilla count, chiseled `NONE`/`FACING`/`ALL`, zero-cost behaviour, the LAN-guest /
  dedicated-server "uses defaults, server authoritative" limit, `menu.info.bookcases`
  local-count note, and the not-implemented list (`enchantment_hint`,
  `dedicated_reroll_catalyst` third slot, `rerolling_takes_enchantment_levels`,
  `max_enchanting_power`, client rendering options).

### Fixed

- **Singleplayer `/reload` server-side anvil model (server facts bridge):** the
  `HostSide::Server` anvil hook now reads a server-side enchantment snapshot built from
  the server game's own tables (`Game::enchantments()` / `item_ids()` / `item_key()` /
  `enchantment_supports()` through the injected `magic_client` helper
  `refresh_server_facts`) instead of the client snapshot. The snapshot is refreshed at
  the start of `station_changed` and `lan_station_created` (both are needed: the owner's
  clicks go through the latter), rebuilt when a `ServerDataLoad` notice (`/reload`, world
  start) marks it stale, and dropped on logout/config unload. After a data pack change
  to `supported_items` + `/reload`, the server model follows the server's tables
  (`[anvil] … vanilla_out=false -> model=none`); before, it kept the login-time facts.
  The client-side prediction keeps the client snapshot; the owner client's stale facts
  still make its own result display show the pre-reload result (Horizon does not resync
  data-driven enchantment definitions to the singleplayer client; ghost result, not
  takeable) — see Known issues and README Limitations.
- **Two new HEAD mixins on existing functions:** `server_facts` (`station_changed`) and
  `server_facts_created` (`lan_station_created`); no new module, no new target. The
  package now has **19 mixins patching 17 functions**, 3 modules. The `eligible` gate
  (singleplayer owner only), refunds, iron-block repair, wear and `&` formatting are
  unchanged; LAN guest/dedicated rules are not enabled.
- **`server_snapshot_builds_skips_rebuilds_and_keeps_a_good_snapshot`** unit test (**24**
  total): first build, `minecraft:`-only filter, unchanged-signature skip (the same
  snapshot Arc), signature rebuild, `ServerDataLoad` dirty rebuild, empty/unreadable
  registry keeping a good snapshot, and clearing; the logout test also covers dropping
  the server snapshot.

### Changed

- Version **0.4.0** in `Cargo.toml`, `Cargo.lock` and `horizon-mod.toml`.
- Launcher note updated: upstream
  [horizon#25626](https://github.com/horizon-rust/horizon/issues/25626) is closed and
  official launcher 0.2.112 native-builds this 19-mixin package (`left_out: []`,
  `native-c666da0-bd1c3f4da59f`, 19 mixins patching 17 functions); 0.2.110 still works.
  Historical 0.1.0–0.3.0 notes below keep their original wording.
- README wording narrowed from "the Easy Magic part has no configurable settings" to
  "the five fee/button/bookshelf keys are configurable with upstream defaults; hint,
  third slot and client rendering modes are not implemented".
- `anvil-log.txt` path comment in `src/anvil_rules.rs` corrected to
  `horizon-mod-data/workstation_showcase/anvil-log.txt`; `magic_power` / `magic_chiseled`
  / `magic_reroll` comments describe the configured behaviour.
- **Easy Magic itself adds no mixins or functions:** the five keys and `easy_magic()`
  reuse the existing 17 mixins / 16 functions and 3 modules. The server-facts follow-up
  adds two HEAD mixins on existing targets (`server_facts` on `station_changed`,
  `server_facts_created` on `lan_station_created`), bringing 0.4.0 to **19 mixins
  patching 17 functions**; same pinned Nightly/Mixins.

### Verified

- Default config: 2 bookshelves (one blocked by a stone slab, one open) + facing
  chiseled shelf with 6 books → `bookcases = 4`; re-roll takes 1 lapis + 5 XP points;
  `&a` anvil rename still gives `钻石剑§aCfgTest`, level unchanged, refund logged, and
  `anvil-log.txt` lines are still written.
- Custom matrix by hot reload: `catalyst=2` takes 2 lapis; `catalyst=0, xp=5` works with
  no lapis stack; `xp=0` leaves XP unchanged; `xp=10` takes 10 points; `0/0` is free;
  `reroll_enchantments=false` hides the button and a click changes nothing; re-enabling
  restores the button/tooltip and re-roll. `lenient=false` gives `bookcases = 3` vs
  `4`; chiseled `FACING/ALL/NONE` gives `4/5/2` (with the non-facing 3-book shelf), and
  restoring `FACING` returns `4`.
- **Server-facts follow-up (0.2.110, fresh env `r9-facts-impl-env`, world `r9facts4`):**
  a fresh env with the follow-up package built `native-c666da0-…` with **19 mixins
  patching 17 functions** (16 s) and `left_out: []`. Default regression (no data pack):
  sword + sharpness-I book → cost 1, `[anvil] … vanilla_out=true -> model=out=… cost=1`,
  take gives the enchanted sword and 30 → 29 levels; `&aImpl` rename → `钻石剑§aImpl`,
  cost 1, level 30 → 30, `[craft] free rename refunded 1 level`; iron block on
  `damaged_anvil` → `chipped_anvil`, block 2 → 1, `[repair] … consumed=1
  creative=false`. Data pack (`enchantable/sharp_weapon` replaced with
  `["minecraft:stick"]`) + `/reload`: **still-open path** (book taken and put back)
  `[anvil] … vanilla_cost=0 vanilla_out=false -> model=none`; **close + reopen path**
  both lines `vanilla_cost=0 vanilla_out=false -> model=none` (before `/reload`:
  `vanilla_cost=1 vanilla_out=true -> model=out=… sharpness 1 … cost=1`). Client ghost:
  the menu still shows the pre-reload result and clicking 650 takes nothing (no
  duplication/loss, no new `[anvil]` line); with `anvil_rules_enabled = false` the same
  ghost result appears and nothing is taken, so it is the client's stale facts. Re-entry
  with the data pack present: server `vanilla_out=false -> model=none`, menu still the
  ghost result. No panic/FATAL/ERROR; sessions quit rc=0.
- 24 unit tests, `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo horizon-mod build` + `check`, the 0.4.0 Easy Magic native build (17 mixins /
  16 functions) and the server-facts follow-up native build (19 mixins / 17 functions)
  all pass.

### Known issues and limits

- **LAN guest / dedicated-server non-default config:** the mod only registers a `Server`
  config; a guest or dedicated client does not receive the host's values and uses the
  defaults for the button/tooltip/affordability/local `bookcases`, while the host/server
  enforces its real config. Default-config LAN behaviour is unchanged (0.3.0 verified);
  a non-default host config can make a guest see a refused button (no charge) or miss a
  free/cheaper re-roll, and its `bookcases` may differ. No config-sync payload in 0.4.0.
- A guest clicking while the host has `reroll_enchantments = false`, non-default LAN
  guests, dedicated servers, and the 0.3.0 `§`-name/wear/iron-block/old-`dim` paths were
  not re-run in 0.4.0 (the latter code is unchanged; `&a` rename/refund was re-checked).
- Re-opening the same enchanting menu alone does not recompute offers/bookcases until a
  slot changes or a re-roll happens (vanilla menu behaviour); config edits are read
  within about a second and apply to the next draw/click/re-roll/recompute.
- `enchantment_hint`, `dedicated_reroll_catalyst` (third slot),
  `rerolling_takes_enchantment_levels`, `max_enchanting_power` and the upstream client
  rendering/tooltip options remain unimplemented; bookshelf power in the count is still
  uncapped (offers cap at 15).
- `lenient_bookshelves = true` still replaces the vanilla transmitter/enchant-power
  path and does not honour modded power providers (unchanged from 0.3.0); with `false`
  the vanilla engine count runs.
- **Singleplayer `/reload` and `supported_items` (owner client display):** the
  server-side anvil model now follows `/reload` (server facts bridge, above), but the
  owner client's own facts stay at their login-time values (for a tag-only
  `supported_items` override, reopening the world does not refresh them either), so the
  anvil screen can show a pre-reload result that the server refuses to take; nothing is
  duplicated or lost. This is Horizon's client-side limit, reproducible with the mod's
  rules off; the server's model matches vanilla's server-side registry. LAN/dedicated
  `/reload` refreshes were not run (the bonus gate is still the singleplayer owner).
- The 0.3.0 known limits for `§`-name scope, portable stations and the anvil log's
  per-keystroke I/O remain; `log_anvil_operations` still defaults to `true`.

## 0.3.0 — 2026-12-22

Fixes the `§` formatted-name rewrite found in QA, unifies the wear config parser,
cleans up the rename-only wear note, and adds a switch for the diagnostic anvil log.
The 0.1.0 and 0.2.0 release assets and notes are unchanged and are not re-issued.

### Fixed

- **Re-placing an item with a `§`-formatted custom name no longer rewrites it.**
  Horizon's `Menu::rename` applies vanilla's `filterText`, stripping `§`, while the
  client's rename box prefills the raw name (`钻石剑Foo§a`); the stripped server text
  (`钻石剑Fooa`) then differed from the hover name and was written back when the item
  was put in the anvil. On the integrated-server owner path with the rules and
  `renaming_supports_formatting` enabled, the client now sends valid legacy `§x` codes
  in the rename text as `&x` (a `MODIFY_VARIABLE` mixin on `remote_anvil_rename`), and
  the anvil model turns them back into `§`. A `§`-formatted item survives being put
  back unchanged, combined with a right input, or edited further; the old
  `§aFoo` → `Fooa` rewrite is gone. `&`→`§` typing, clearing a name, right-input
  merges, the exact free-rename refund ticket and old saves keep working.
  LAN guests, dedicated servers, rules-off and `renaming_supports_formatting = false`
  keep Horizon's vanilla filter (documented limit); for items whose enchantments are
  outside the runtime snapshot, the vanilla-merged output gets the transported `§`
  name restored instead of leaking `&` text.
- **Wear config parsing matches the mod's config parser.** `wear_config` now calls
  the mod's public `parse_wear_settings` instead of its own `!= "false"` line parser:
  exact `true`/`false`, quoted values, `#` comments (outside quotes), repeated keys
  (last valid wins), invalid booleans/numbers keeping the previous value, finite
  `0.0–1.0` clamp, `anvil_rules_enabled = false` → vanilla 0.12/non-risk-free.
- **Rename-only wear note no longer leaks from portable stations or across worlds.**
  `lan_anvil_note` leaves the note false for portable stations (which never call
  `anvil_used`); `wear_reset_on_server_stop` clears it when a world stops and its
  configs unload; a `§`-formatted name re-placed with no visible change is treated as
  rename-only (risk-free) even though the transported text differs on the wire.
- **Docs:** replaced the 0.2.0 known-issue entry with the fix, corrected the wear-scope
  wording (a remote client does not predict wear), added the `§`-name scope, portable
  station and log-IO notes, and the `log_anvil_operations` setting.

### Added

- **`log_anvil_operations`** (default `true`, in the server config): when `false`,
  `anvil-log.txt` is not read or written at all, including the per-keystroke update
  lines from the rename box; the anvil rules and results are unchanged.
- **21 unit tests** (two more than 0.2.0): `parse_wear_settings` (shared comments,
  quoted `false`, invalid booleans/numbers, repeated keys, clamp), `log_anvil_operations`
  parsing, and `canonical_legacy_name` (case-folding only format codes, `&` transport
  comparison).
- **Three new mixins:** `anvil_rename_keep_formatting` (`MODIFY_VARIABLE` `name` store in
  `remote_anvil_rename`), `wear_reset_on_server_stop` (HEAD `native_configs_server_stop`);
  `lan_anvil_note` now also binds `game`/`conn` for the portable check. The package has
  **17 mixins patching 16 client functions**, 3 modules.

### Changed

- Version **0.3.0** in `Cargo.toml`, `Cargo.lock` and `horizon-mod.toml`.
- README verification section for 0.3.0 (21 tests, 17/16 mixins/functions, OOS-1 baseline
  vs fixed in-game evidence, wear/risk-free, `log_anvil_operations=false`, `&` refund).
- The 0.1.0 and 0.2.0 release notes/assets stay historical; no 0.2.111 run is possible
  while horizon#25626 is open.

### Known issues and limits

- **`§` name preservation is scoped** to the integrated-server owner path with
  `anvil_rules_enabled` and `renaming_supports_formatting` on; LAN guests and dedicated
  servers keep Horizon's vanilla stripping (and the old rewrite). Clearing a name,
  iron-block repair, old-`dim` saves and LAN/dedicated paths were not re-run in 0.3.0
  (unchanged code; R6 QA covered them; clear-name control-socket input was unreliable
  this session).
- A `§`-formatted name re-placed unchanged on the owner path participates in the
  free-rename pricing only when a result exists (for example a right input or edited
  text); placing a single item unchanged produces no result slot and the input keeps its
  original name.
- The singleplayer `/reload` `supported_items` limit (Horizon client API) and the
  `menu.info.bookcases` LAN-guest local-count note from 0.2.0 remain.
- Portable stations, LAN guests and dedicated servers were still not exercised in game.

## 0.2.0 — 2026-12-21

Fixes for the defects found in the 0.1.0 QA and review, plus the first unit tests and a
correction pass on the documentation. The 0.1.0 release asset and its published page are
not changed or re-issued.

### Fixed

- **Old entries without `dim` render again.** An entry written by an early prototype
  (no `dim` key) is treated as part of the dimension holding it, so it renders on its
  block and keeps, restores and drops normally. Data is not rewritten in bulk: the
  missing field stays absent in the saved NBT until the entry is stored again, when the
  current dimension is filled in. Entries that do carry a dimension stay in their own
  dimension; a synced chunk's entries for another dimension are never dropped by the
  watch.
- **The enchantment snapshot refreshes when only `supported_items` changes.**
  `tags_updated` now marks the snapshot stale (`SNAPSHOT_DIRTY`) and `client_tick_pre`
  rebuilds it even when the `(id, max_level, anvil_cost)` signature is unchanged; the
  item/support cross-product is still built only on a change, so the normal tick cost is
  one `enchantments()` read and one atomic load. An empty/unreadable registry after a
  tags notice drops the previous server's snapshot instead of keeping it, and the
  snapshot and flags are dropped when leaving the world. `/reload` with a world data
  pack was exercised; the singleplayer client-API limitation for changing
  `supported_items` is documented under Known issues.
- **`menu.info.bookcases` no longer reads 0 on server-side enchanting menus.** The
  remote branch now counts the local shelf power (lenient ring + facing chiseled
  shelves) on two new HEAD mixins: `magic_bookcases` on `station_changed` and
  `magic_bookcases_data` on `remote_station_data` (opening a server's menu creates the
  client station without `station_changed`; its data packets fill the count). Offers
  and clues still come from the server. Verified: 2 shelves + 6 chiseled books → 4;
  0 shelves → 0; 2 shelves → 2.
- **Free-rename refund is exact, and no longer leaks to LAN guests or dedicated
  servers.** `anvil_update` records a refund ticket per `(player, block)` (player,
  block, left/right/output SNBT) only when it actually prices a `model.cost == 0`
  rename-only result at 1 level
  (`price_free_rename`), on the server side and only when the integrated-server-owner
  eligibility holds. `anvil_craft_post` refunds only a matching ticket and consumes it;
  the old `xp_cost == 1` / `right.is_none()` / name-change heuristics are gone, so a
  vanilla rename on a guest or dedicated server, a repair/enchant costing 1, or a free
  rename plus a zero-cost repair is neither refunded nor missed. Tickets are cleared on
  each new server-side `anvil_update`, on logout and on config unload.
- **Iron-block anvil repair is gated like the rest of the rules.** It runs for the
  integrated server's owner only (singleplayer/LAN host); a LAN guest or dedicated
  server gets the vanilla click. A client predicts the cancel only when connected to
  its own integrated server (`INTEGRATED_SERVER`), so a modded client on an unmodded or
  differently configured server no longer predicts a cancel the server will not perform.
  Creative players repair the anvil without consuming the iron block (as Easy Anvils
  does); survival still consumes one.
- **Config and session state no longer outlive a world.** `config_unloading` resets the
  loaded config to the defaults and clears the snapshot and refund ticket;
  `client_player_logging_out` clears `INTEGRATED_SERVER`, the pending snapshot and a
  refund ticket. A world whose `serverconfig/` cannot be loaded starts from the defaults
  instead of the previous world's settings.

### Added

- **19 unit tests** in `src/anvil_rules.rs` for the pure helpers: config parsing
  (default, full override, invalid values and clamping, comments and quoted `#`, unknown
  and forward-compat keys), `apply_prior_work_penalty` (`limited`/`vanilla`/`none`, the
  per-step cap and the 0–127 sequence), `free_rename_cost` scopes, `increased_repair_cost`
  (including saturation), `apply_formatting` (full code table, case, `&&`, trailing
  code, UTF-8), `clean_patch`, `tag_u32`, `set_level`, `repaired_block`, `is_blank`,
  `runtime_signature`, `price_free_rename`, and the free-rename ticket/claim and
  session-reset rules.
- **Anvil wear settings now apply:** `anvil_break_chance` (default 0.05 instead of
  vanilla's 0.12) and `risk_free_anvil_renaming` (rename-only takes never wear the
  anvil). A HEAD on the server-side take (`lan_station_combined` + `anvil_used`) reads
  the loaded server config through a support module injected into
  `native_configs.rs`, skips the wear roll for rename-only takes when configured, and
  keeps vanilla block transitions, break path, level events and creative behaviour;
  `anvil_rules_enabled = false` keeps vanilla wear (0.12, including renames). The two
  config keys were accepted but had no effect since 0.1.0.
- Two new HEAD mixins for the remote `bookcases` count (`magic_bookcases`,
  `magic_bookcases_data`), the anvil-wear HEADs (`lan_anvil_note`, `anvil_used_head`)
  and their helper files; the package now has **15 mixins patching 14 client
  functions** and 3 injected modules.

### Changed

- Version **0.2.0** in `Cargo.toml`, `Cargo.lock` and `horizon-mod.toml`.
- Documentation corrections: 12 client functions (13 mixins, not 11 mixins/10
  functions); attachment sync is limited to clients that negotiated `horizon:attachment_sync`;
  the vanilla 15 cap is on bookshelf power used for offers, not on level cost; chiseled
  bookshelf contributions are summed before the floor division; `&` formatting is a
  Workstation Showcase extension (Easy Anvils accepts literal `§`); the Easy Magic
  values are fixed at upstream defaults while upstream Easy Magic has its own config;
  the re-roll tooltip is only shown with an offer; the `too_expensive_limit = -1` cap
  note, the free-rename edge and the LAN/dedicated scope are stated where they apply;
  the old-entry `dim` note is replaced by the fixed behaviour.
- **0.1.0 release notes and assets are kept as historical** (the published 0.1.0 page
  wording is not edited and the asset is not re-uploaded).

### Known issues and limits

- Anvil wear was verified in singleplayer's integrated server; LAN guests and dedicated
  servers use the same server-side path in code, but were not run in game. A remote
  client's own wear prediction is unchanged (the server's block update corrects it).
- In singleplayer, Horizon's client-side `enchantment_supports` reads the prepared base
  resources and `/reload` does not resync data-driven enchantment definitions to the
  client; a world data pack that changes `supported_items` is therefore not reflected
  in the mod's cost model even after `/reload` or reopening the world (vanilla's result
  follows the server's registry). The snapshot itself is rebuilt on the tags notice.
- **Not tested in game:** LAN guests and dedicated servers (the eligibility/ticket,
  prediction and anvil-wear gates are covered by code paths and unit-tested pure helpers
  only), and multi-dimension LAN guests.
- **Pre-existing rename-box issue (not fixed in 0.2.0):** an item whose custom name
  already contains literal `§` formatting codes can have that name rewritten when it is
  put back into the anvil with the rename box's prefilled text (for example
  `钻石剑Foo§a` → `钻石剑Fooa`). The rename path is unchanged from 0.1.0; it is recorded
  for a later fix. The 0.1.0 QA covered singleplayer keep/restore/drop,
  cross-dimension isolation, `damaged_anvil` result taking and chunk unload/reload.
- The general limits from 0.1.0 still apply (no Easy Magic settings in this mod, no
  hopper/comparator integration, no full enchantment hint list, no item model animation,
  no modded bookshelf power providers, uncapped shelf count, 0 levels cannot take a free
  rename, `/setblock`/explosion drops are detected on the next tick, and the mod is
  incompatible with `easymagic` and untested with `toocheap`/`bebpm`).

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
