**Project:** `workstation_showcase` (existing native mod; 0.4.0, 0.3.0 and 0.2.0 published via #3678, #3652 and #3446)

**File:** https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.4.1/workstation_showcase-0.4.1.hmod

Updates `mods/workstation_showcase.toml`: adds the 0.4.1 `[[versions]]` record above the retained 0.4.0, 0.3.0 and 0.2.0 records, and updates the Requirements paragraph for Horizon 26.4.1. Icon, authors, owners, owner_ids, licence, source and the rest of the description are unchanged.

- [x] I made it, or I am allowed to publish it, under the licence the entry names.
- [x] If it ports or translates another mod, the original's licence allows it (or its authors agreed), and my page credits and links the original.
- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.
- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author or publisher and responsible for it; the Horizon project is not.
- [x] The `source` link has the code this file was built from.
- [x] I ran `cargo horizon-mod check <file>` and it passed.

### Port / licence note (unchanged)

Workstation Showcase is a merged, independent implementation of behaviour from three MPL-2.0 mods by **Fuzs** — [Visual Workbench](https://github.com/Fuzss/visual-workbench), [Easy Magic](https://github.com/Fuzss/easymagic) and [Easy Anvils](https://github.com/Fuzss/easy-anvils) — and it adapts code and the re-roll button sprites from **lavoide**'s [Easy Magic 0.4.2 native/mixins port](https://github.com/lavoide/horizon-ports/tree/main/easymagic) (MPL-2.0). MPL-2.0 permits this. The three originals and the port are credited and linked in the registry description, the repository README, `NOTICE` and here. No upstream source files from the Fuzs mods were copied verbatim; the adapted part is limited to the re-roll button/lenient bookshelf helpers and `src/client.rs`, as listed in `NOTICE`. Not affiliated with or endorsed by Fuzs or lavoide.

### Details

- **Release asset:** `workstation_showcase-0.4.1.hmod`, **128830 bytes**, SHA-256 `ecd8503e423c7b63731e5aba8c252388c49229982952fb0346b8db0b6228bdfe`, attached to tag `v0.4.1` (2026-12-27T23:33:51Z / 2026-12-28 07:33:51 +08:00): https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.4.1/workstation_showcase-0.4.1.hmod
  Tag `v0.4.1` = `2c20de8666ea1d2d32b3d5432b480ef558695070`; the release asset was downloaded and compared byte-for-byte with the local build of that tag (identical). CI #11 and Release #6 on `2c20de8666ea1d2d32b3d5432b480ef558695070` succeeded.
- **0.4.1 changes (over 0.4.0 in the registry):**
  - **Minecraft 26.4.1 / Horizon Nightly 2026-12-27 `050b304`:** re-cut with `[native] game = "26.4.1"`, `horizon = "050b30414bdb49c022cc73e0bcdee6af25f6ea6a"`; Horizon Mixins stays `4b21053b491513f3991272cca1898e39889de06c`. `src/` is byte-identical to 0.4.0; there are no behaviour or source changes.
  - **Why:** Horizon's current Nightly targets **Minecraft 26.4.1** — a 26.4.1 instance leaves a 26.3 package out of its native build ("Made for the Dec 27 update only … different Minecraft version") — and the current releases list no longer pins `horizon@c666da0` as a **build source**, so launcher 0.2.139's `native-build` refuses 0.4.0 with "horizon@c666da0… is a source Horizon's releases list doesn't pin…". 0.4.0, 0.3.0 and 0.2.0 remain published for Horizon 26.3 Nightly `c666da0`; 0.4.1 is the version for current launchers/Nightlies.
- **Format:** `native-1/050b30414bdb49c022cc73e0bcdee6af25f6ea6a/4b21053b491513f3991272cca1898e39889de06c`, exact-build-only; 19 mixins patching 17 client functions and 3 injected modules. Checker output:
  ```text
    workstation_showcase 0.4.1 (native-mod, format native-1/050b30414bdb49c022cc73e0bcdee6af25f6ea6a/4b21053b491513f3991272cca1898e39889de06c, for 26.4.1)
    128830 bytes, SHA-256 ecd8503e423c7b63731e5aba8c252388c49229982952fb0346b8db0b6228bdfe, unsigned
    native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
  Nightly compatibility: exact-build-only ([[native.mixin]]). Pinned to Nightly build 050b30414bdb49c022cc73e0bcdee6af25f6ea6a. Rebuild for each Nightly.
  ```
- **Tests / native / QA:** 24 unit tests; `cargo fmt -- --check` and `cargo clippy --all-targets -- -D warnings` clean. Official launcher **0.2.139**, fresh isolated environment, Nightly **2026-12-27 `050b304`**: `native-build` → `route: prebuilt`, `left_out: []`, 19 mixins patching 17 functions, 3 modules, `native-050b304-d866ee2be16b` on the exact release asset (52 s; candidate build took 25 s with tools cached, first build 80 s). Independent in-game QA on 26.4.1 (`r14wsqa`): (candidate version string 0.5.0; `src/` identical to this 0.4.1 release, only version strings differ): **PASS, no P0/P1, no crash/panic/mod errors, no obvious rendering errors** — three-station keep/restore/display/drop and relaunch persistence (item conservation, enchantment components, enchanting seed/offers), free rename `&aQA`→`钻石剑§aQA` with exact 1-level refund, `§` name preservation with halved enchanted-book cost 2→1, iron-block right-click repair damaged→chipped→anvil (1 block/stage), Easy Magic re-roll (1 lapis + 5 XP, seed change), `lenient_bookshelves` 4→3, chiseled `FACING/ALL/NONE` 4/5/2, `reroll_enchantments=false` hidden + click ignored, catalyst/XP 2/10 and 0/0 hot reload, `anvil_rules_enabled` hot reload, `/reload`, byte-identical default config regeneration and old 0.3.0 config with unknown keys. Not re-run in 0.4.1: prior-work penalty sequence, `too_expensive_limit`, wear/risk-free rename, material/item combine, data-pack tag + `/reload` facts bridge (#25930), world-level `serverconfig/`, LAN/dedicated, old `dim` migration, `toocheap`/`bebpm` coexistence (0.4.0 evidence applies; `src/` unchanged).
- **Known limits:** unchanged from 0.4.0 — owner-only anvil rules, `/reload` ghost display (no take/dupe), LAN guests do not get the host config, `easymagic` incompatible, shelf count not capped, etc. 0.4.1 did not re-run the LAN/dedicated-server paths; the 0.4.0 LAN results remain in the entry's description/0.4.0 changelog. Full list in the entry description.
- **CI / release:** CI #11 and Release #6 on `2c20de8666ea1d2d32b3d5432b480ef558695070` succeeded; 0.4.0 (#3678), 0.3.0 (#3652) and 0.2.0 (#3446) remain published; 0.1.0 historical.
