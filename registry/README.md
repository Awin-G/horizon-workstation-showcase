# Registry submission kit — Workstation Showcase

This folder holds the materials for updating **Workstation Showcase**
(`workstation_showcase`) in
[`horizon-rust/horizon-mods`](https://github.com/horizon-rust/horizon-mods).

| File | Use |
|---|---|
| `mods/workstation_showcase.toml.txt` | Copy to `mods/workstation_showcase.toml` in the registry pull request |
| `icons/workstation_showcase.png` | Copy to `icons/workstation_showcase.png` in the registry pull request (256×256, original art, unchanged) |
| `pr-body.md` | Pull request description; it links the release asset so the `stage` workflow can fetch and stage it |

The `.toml` is stored as `.toml.txt` so the smart-pack loader does not mistake the kit copy
for a second mod under the repository root.

## Current kit: 0.4.1 (2026-12-28)

Registry entry `mods/workstation_showcase.toml` on `main` is the base; this kit adds the
0.4.1 `[[versions]]` record above the retained 0.4.0, 0.3.0 and 0.2.0 records and updates
the Requirements paragraph for Horizon 26.4.1.

- Release asset: <https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.4.1/workstation_showcase-0.4.1.hmod>
  (128830 bytes, SHA-256 `ecd8503e423c7b63731e5aba8c252388c49229982952fb0346b8db0b6228bdfe`, attached to tag `v0.4.1`; CI #11 and Release #6 succeeded).
- 0.4.1 targets **Minecraft 26.4.1 / Horizon Nightly 2026-12-27 `050b304`** with Horizon
  Mixins `4b21053b491513f3991272cca1898e39889de06c`; `src/` is identical to 0.4.0.
- The current releases list no longer pins `horizon@c666da0` as a build source, so
  launcher 0.2.139 cannot native-build 0.4.0; 0.4.0 and earlier stay published for
  Horizon 26.3.

Previous submissions: 0.4.0 PR [#3678](https://github.com/horizon-rust/horizon-mods/pull/3678),
0.3.0 PR [#3652](https://github.com/horizon-rust/horizon-mods/pull/3652),
0.2.0 PR [#3446](https://github.com/horizon-rust/horizon-mods/pull/3446).
