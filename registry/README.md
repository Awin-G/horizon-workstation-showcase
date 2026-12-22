# Registry submission kit — Workstation Showcase

This folder holds the materials for submitting **Workstation Showcase**
(`workstation_showcase`) to
[`horizon-rust/horizon-mods`](https://github.com/horizon-rust/horizon-mods).
The `.toml` is stored as `.toml.txt` because the pinned `c666da0` packer refuses any
extra `.toml` file under the project root.

| File | Use |
|---|---|
| `mods/workstation_showcase.toml.txt` | Copy to `mods/workstation_showcase.toml` in the registry pull request |
| `icons/workstation_showcase.png` | Copy to `icons/workstation_showcase.png` in the registry pull request (256×256, original art) |
| `pr-body.md` | Pull request description; it links the release asset so the `stage` workflow can fetch and stage it |

The release asset is attached to tag `v0.2.0`:
<https://github.com/Awin-G/horizon-workstation-showcase/releases/download/v0.2.0/workstation_showcase-0.2.0.hmod>
(110,247 bytes, SHA-256 `e2158b1ee64bbd164e024ef96cb26fc5e453bd51043aaf888be17df2725e87e9`).
The 0.1.0 release/tag remain for history and are not in the entry.

The package contains 15 mixins (14 functions) and 3 modules; build proof was obtained with
the official launcher **0.2.110** against Nightly `c666da0`
(`native-c666da0-c803ccee828e`), because launcher 0.2.111 cannot native-build mixin
packages until upstream
[horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626) is fixed.
The registry PR is [#3446](https://github.com/horizon-rust/horizon-mods/pull/3446).
