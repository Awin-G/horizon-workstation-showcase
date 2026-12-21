# Workstation Showcase

Keep what you leave on the **vanilla** crafting table, anvil and enchanting table: close
the screen and the items stay in the block, reopen it and they are back, they sit
displayed on the block in the world, and they drop when the block is broken. No new
blocks or items are added — the three stations are the vanilla `minecraft:*` blocks.

<p align="center"><img src="icon.png" width="128" alt="Workstation Showcase icon"></p>

| | |
|---|---|
| Mod id | `workstation_showcase` |
| Version | `0.3.0` |
| Horizon | 26.3, native API 0.2; pinned to `c666da0ce8ba97d5542e9d321d40f9df10455e29` and Mixins `4b21053b491513f3991272cca1898e39889de06c` |
| Side | both (client hooks and rendering; server-side rules) |
| Licence | MPL-2.0 |
| Source | <https://github.com/Awin-G/horizon-workstation-showcase> |

> 中文简介：工作站陈列把原版工作台、铁砧、附魔台变成“会留住物品的展示台”：关闭界面后物品
> 留在方块里、重开恢复、在方块上方以 3D 模型展示（工作台/铁砧像落地物微浮自转，附魔台更高
> 更大并绕台面公转，工作台/铁砧结果显示在上方）、破坏或替换时掉落、退出重进仍在；不新增或
> 替换任何方块/物品。另含 Easy Anvils 规则（取消过于昂贵、limited 累计惩罚、免费改名、`&`
> 格式码、铁块修复铁砧、配置热重载）与 Easy Magic 加分项（附魔台重掷按钮 1 青金石 + 5 经验、
> 宽松书架、朝桌雕纹书架供能）。行为参考 Fuzs 的 Visual Workbench / Easy Magic / Easy Anvils
> （均 MPL-2.0）与 lavoide 的 Easy Magic 0.4.2 移植，按 MPL-2.0 署名并链接；与 registry 中
> 的 `easymagic` 不能同装；与 `toocheap`、`bebpm` 功能重叠但未联合测试，建议每个领域只留一个。
> 0.2.0 修复旧原型条目缺 `dim` 不渲染、数据包更新后附魔快照不刷新、服务端附魔台
> `menu.info.bookcases` 读 0，并把免费改名退款与铁块修复收紧到集成服 owner，修正
> LAN 访客/专用服的行为与文档一致性；0.3.0 修复带 `§` 格式名称的物品重放铁砧被改写
> （`钻石剑Foo§a` → `钻石剑Fooa`），统一 wear 配置解析、补习性状态清理，并新增
> `log_anvil_operations` 日志开关；详见 `CHANGELOG.md`。

## What it does

### The three stations

| Behaviour | Crafting table | Anvil (all three variants) | Enchanting table |
|---|---|---|---|
| Kept on close | 3×3 grid | Both input slots | Item + lapis lazuli |
| Restored on reopen | Counts, damage, enchantments, custom name and other components | Same; result and cost recomputed | Same; offer slots/clues recomputed from the kept seed |
| Shown on the block | 3×3 items on the tabletop | Two items on the top face | Item and lapis floating above the book |
| Result shown | Result item floating above the centre while one exists | Result item floating above the centre while one exists | — |
| Dropped when removed | Kept inputs drop at the block | Kept inputs drop at the block | Kept item and lapis drop at the block |

- **Closing** a station's screen (Esc, closing the window, walking away, switching
  screens) stores the items still in its input slots in a per-chunk attachment and clears
  those slots, so vanilla does not hand them back to your inventory. The result slot is a
  derived slot: it is never stored for keeping or dropping; the world display keeps a
  snapshot of it only while it is shown.
- **Reopening** puts the kept inputs back into the vanilla menu, with their components
  intact, and lets vanilla recompute the result, cost and offers. The enchanting seed is
  kept too, so the offers and clues match what you saw before.
- **Removing** the block — mining it, an explosion, or replacing it with `/setblock` or
  `/fill` — drops the kept inputs at its position as normal item entities. The block itself
  follows the vanilla drop rules (an anvil and an enchanting table need a pickaxe). If the
  block is gone and its chunk is not loaded, the entry is kept and handled the next time
  the chunk is loaded and ticking.
- **Persistence:** data lives in the chunk attachment `workstation_showcase:showcase`
  (saved with the chunk and synced to clients that can see the chunk and negotiated
  attachment sync, i.e. Horizon clients running the mod; a client without it keeps the
  vanilla block view), so reopening, relogging and restarting keep everything. Each block
  position has its own entry, and entries carry their dimension, so the Overworld and
  the Nether never mix. Entries from 0.1.0 or the early prototype that have no `dim`
  field count as part of the dimension holding them: they render, keep, restore and
  drop normally, and they gain the dimension the next time the station is stored (data
  is not rewritten in bulk). A world last saved with 0.1.0 shows Horizon's mod-version
  notice (`workstation_showcase, saved with 0.1.0, now 0.2.0`) with **Back Up and Open**
  / **Open Without a Backup**; after opening, the old entries are read as described.
- **Empty stations stay empty:** opening and closing an empty station creates no entry,
  and breaking it drops nothing extra. Taking the result (for example Shift-clicking the
  crafting result) empties the inputs and removes the entry as usual.
- **Creative and survival** both keep and restore. Multiplayer/LAN: the data is synced
  from the chunk attachment, but guest clients were not exercised in the test sessions
  (see [Limitations](#limitations)).

### Items on the blocks

- Workbench and anvil items are drawn like vanilla **dropped items** (`DisplayContext::Ground`):
  the lowest point rests on the tabletop (plus a small bob), each item spins slowly around
  the vertical axis with its own phase and has a fixed world orientation — nothing turns
  to face the camera.
  - Workbench: a 3×3 layout, 0.26 blocks apart, scale 0.40.
  - Anvil: the two inputs sit at x = ±0.16, scale 0.48.
  - Results: centred 1.30 blocks above the block, scale 0.50 (workbench) / 0.52 (anvil);
    nothing is drawn while the result is empty.
- Enchanting table: the item and the lapis float higher (base height 1.14, scale 0.56,
  above the book and larger than the other stations), each spinning and bobbing on its
  own, and the pair **orbits the centre of the tabletop** at radius 0.40, half a turn
  apart (about 0.7 rad/s, roughly 9 seconds per revolution).
- Rendering happens in the world's item-display pass with the game's lighting and
  materials, so enchanted items show the glint, and night darkness applies. It is drawn on
  every client that sees the chunk and negotiated attachment sync (the data is part of
  the chunk attachment). Only chunks within four chunks of the camera are scanned, and
  entries are filtered by dimension; an entry without a dimension counts as the current
  dimension.

### Easy Anvils rules

Ported from Fuzs' Easy Anvils as native hooks (not a mixin), with the same cost model
available in config:

- **Integrated-server owner only (singleplayer or LAN host):** the cost rules need the
  game's enchantment registry, which Horizon exposes only to the client; they run when
  the acting player is the integrated server's owner. The same gate covers the
  free-rename refund and iron-block anvil repair, and clients predict the repair cancel
  only when connected to their own integrated server. On a dedicated server, or for a LAN
  guest, every one of these rules is skipped and the anvil stays vanilla. LAN play was
  not exercised in the test sessions. This is a limit of reading enchantment facts at
  runtime (no bundled game-data table) and is stated under [Limitations](#limitations).
- **No "Too Expensive!"** by default: the level cap is lifted (`too_expensive_limit = -1`;
  set it to `40` for vanilla's cap).
- **Limited prior-work penalty** by default: reworking an item costs more, but each step
  grows by at most `maximum_prior_work_penalty_increase` (4) instead of doubling forever;
  `prior_work_penalty` can be `"limited"`, `"vanilla"` or `"none"`. Under the default cap
  the limited penalty after 0–5 prior repairs is 0, 1, 3, 7, 11, 15 (then +4 each).
- **Rename/repair costs** configurable (`rename_and_repair_costs = "fixed"` default), and
  renames/repairs do not add prior-work penalty by default; enchanted books keep the
  vanilla half-cost rule.
- **Free renaming** for all items by default (`free_renames = "all_items"`; also
  `"name_tags_only"` or `"never"`). A free rename shows a cost of 1 level and refunds it
  after the operation, so it nets 0 levels but needs at least 1 level shown at click time.
  The refund is issued only for the exact operation the mod priced as a free rename
  (`anvil_update` records the player, block, inputs and output); a vanilla rename on a
  LAN guest or dedicated server, or a repair/enchant that merely costs 1 level, is never
  refunded.
- **`§` names survive the anvil:** an item whose custom name already contains legacy `§`
  formatting codes (for example `钻石剑Foo§a`) keeps that name when it is put back in
  the anvil, taken out unchanged, right-clicked with a right input or renamed further.
  The client sends valid `§x` codes in the rename text as `&x`; the mod's model turns
  them back into `§` instead of letting Horizon's rename filter strip them. This applies
  on the integrated server's owner path with the rules and `renaming_supports_formatting`
  enabled; LAN guests/dedicated servers keep Horizon's vanilla stripping (the old
  `钻石剑Foo§a` → `钻石剑Fooa` behaviour). See [Limitations](#limitations).
- **`&` formatting codes** in a renamed item become `§` codes (`renaming_supports_formatting`)
  — a Workstation Showcase extension: Easy Anvils 26.3 accepts literal `§` codes in the
  rename box, while this mod also converts `&` codes.
- **Iron-block anvil repair:** right-clicking a damaged or chipped anvil with an iron
  block repairs it one stage; survival consumes one iron block and creative does not
  (`anvil_repairing`). Integrated-server owner only, as above: a LAN guest or dedicated
  server gets the vanilla click.
- **Anvil wear:** a survival take wears the anvil by one stage (and a damaged anvil
  breaks) with a configurable chance, `anvil_break_chance = 0.05` instead of vanilla's
  0.12. A rename-only take (no right input; custom name changed or cleared, or a
  `§`-formatted name re-placed with no visible change) never wears the anvil while
  `risk_free_anvil_renaming = true`; renaming together with a repair or enchantment
  still wears it. Creative takes never wear the anvil; a portable anvil (opened by a mod
  with no block) is not worn by this mod. The take is handled on the server side
  (singleplayer's integrated server and the same LAN/dedicated server path);
  `anvil_rules_enabled = false` keeps vanilla wear.
- **Configuration hot-reload:** settings are re-read about once a second, so rules can be
  switched off and on without restarting. `anvil_rules_enabled = false` makes every anvil
  hook a no-op and returns the anvil to vanilla behaviour. Leaving a world drops its
  loaded server config, so the next world starts from the defaults or its own override.

### Easy Magic extras

Behaviour from Fuzs' Easy Magic via the archived `easymagic` 0.4.2 port:

- **Re-roll button** on the enchanting screen, drawn at the left of the panel (38×27 at
  +(14, 16)): with a valid offer, one lapis and 5 experience points it re-rolls the
  offers; in creative it is free. It is dimmed when the item has no offer, lapis is
  missing or experience is short, and a click in that state costs nothing and sends
  nothing. A successful re-roll takes 1 lapis, pays 5 XP points (this can take a level and
  fill the bar, as vanilla's own payment helper does), picks a new seed and recomputes the
  offers and clues. With an offer, the tooltip shows the cost with unaffordable parts in
  red; with no offer the button is disabled without a cost tooltip.
- **Lenient bookshelves:** a bookshelf two blocks away counts when the block between it
  and the table is not a full block; torches, carpets and slabs do not block it.
- **Chiseled bookshelves:** facing chiseled bookshelves add one enchantment power for
  every three books in them, on top of the normal ring count; all facing shelves' books
  are summed before the floor division (two shelves with two books each add one power in
  total, not one each).
- The kept item and lapis, the re-roll state and the seed survive closing and reopening;
  `screenshots/` and the acceptance notes show the re-roll button, the disabled states,
  a successful re-roll, the power table 0–15 and the chiseled/lenient cases.
- **`menu.info.bookcases`:** the diagnostic control-socket field reports the same local
  shelf power as the screen (lenient ring plus facing chiseled shelves) on a server-side
  enchanting menu too; the offers themselves still come from the server.
- **Configuration:** Workstation Showcase does not expose settings for the Easy Magic
  part; it fixes the upstream defaults (1 lapis + 5 XP, free in creative, lenient
  shelves, chiseled bookshelves facing the table, shelf power capped at 15 for offers).
  Upstream Easy Magic 26.3 has its own config (re-roll toggle and costs, hint mode,
  `max_enchanting_power`, shelf rules), which this mod does not read.

### What stays vanilla

Crafting, Shift-clicking the crafting result, anvil repair/combine costs and taking
results (levels are deducted by the engine), enchanting lapis and level deduction, block
drops, and every other station menu. The mod only takes over keeping, restoring,
dropping, displaying and the bonus rules above. Enchanting still deducts `button + 1`
levels (1/2/3) and the same number of lapis when you pick an offer, exactly as vanilla
does; that is the engine's behaviour, not a mod defect.

## Install

### Horizon launcher, from GitHub

1. Open the Horizon launcher → **Mods** → **Add from GitHub**.
2. Enter `https://github.com/Awin-G/horizon-workstation-showcase`.
3. Approve native code: native mods are compiled on your machine against the exact SDK
   of their pinned Horizon build and run with the same access to your computer as the
   game.

**Launcher version note (2026-12-21).** This mod contains 17 mixins and 3 modules. The
official Horizon launcher **0.2.110** installs it from GitHub, native-builds it and runs
it (verified; see [Verification](#verification-030)); use 0.2.110 if you have it. The
current launcher **0.2.111** cannot native-build a mod that contains mixins at the time of
writing: its released tool list does not pin the Mixins tool revision this package pins
(`4b21053b491513f3991272cca1898e39889de06c`), tracked upstream as
[horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626). Once
that list includes `4b21053b491513f3991272cca1898e39889de06c` (or the issue is fixed), the same package should build on
0.2.111 as well. Mods without mixins — for example Silly Moves — are unaffected and build
on 0.2.111.

The release is built for Horizon 26.3 Nightly `c666da0`
(`c666da0ce8ba97d5542e9d321d40f9df10455e29`) with Mixins
`4b21053b491513f3991272cca1898e39889de06c`; native mods are rebuilt when the Horizon
build changes.

### Registry

Once the registry submission (`horizon-rust/horizon-mods`) is merged, the mod is available
from the launcher's mod browser and [playhorizon.dev/mods](https://playhorizon.dev/mods)
as `workstation_showcase`. The submission kit lives in this repository's `registry/`
directory.

### Notes

- **Do not install together with `easymagic`.** Both mods keep and restore the enchanting
  table's contents and both add the re-roll button; they share the same engine hooks and
  are not supported together — enable only one of them. See
  [Compatibility](#compatibility).
- No other mod is required. `toocheap` and `bebpm` overlap in features; see below.
- Works in singleplayer with nothing else installed. LAN guests were not tested (see
  Limitations); the data is synced through the chunk attachment.

## Configuration

File: `<game dir>/config/workstation_showcase-server.toml`; a world can override it at
`<world>/serverconfig/workstation_showcase-server.toml`. The file is created with defaults
and comments, is hot-reloaded about once a second, and ignores unknown keys; leaving a
world drops the loaded server config, so the next world starts from defaults or its own
`serverconfig/` copy. Costs are in enchantment levels. The Easy Magic part has no
configurable settings in Workstation Showcase (its values are fixed at the upstream
defaults).

| Key | Default | Meaning |
|---|---|---|
| `anvil_rules_enabled` | `true` | Master switch for the Easy Anvils rules. `false` makes every anvil hook a no-op, restores vanilla anvil wear (0.12, including renames) and leaves the anvil vanilla; still hot-reloaded. |
| `prior_work_penalty` | `"limited"` | How working an item before changes later costs: `"limited"` (grows, capped per step; default cap gives 1, 3, 7, 11, 15, … after successive prior repairs), `"vanilla"` (doubles), `"none"`. |
| `maximum_prior_work_penalty_increase` | `4` | Largest increase of the prior-work penalty per operation under `"limited"`. |
| `rename_and_repair_costs` | `"fixed"` | How renames/repairs pay prior-work penalty: `"fixed"` (ignore it), `"limited"` (cap just below the limit), `"vanilla"`. |
| `penalty_free_renames_and_repairs` | `true` | Rename/repair-only operations do not increase the prior-work penalty. |
| `penalty_free_enchants_for_books` | `true` | Combining two enchanted books does not increase the prior-work penalty. |
| `too_expensive_limit` | `-1` | Highest allowed level cost; `-1` lifts the cap; `40` is vanilla's "Too Expensive!". Even with `-1`, the limited rename/repair clamp uses 40 as its base (as upstream does). |
| `free_renames` | `"all_items"` | Free renames: `"all_items"`, `"name_tags_only"` or `"never"`. |
| `halved_book_costs` | `true` | Enchanted-book costs are halved (vanilla behaviour). |
| `repair_with_material_unit_cost` | `1` | Level cost per valid repair material applied. |
| `repair_with_material_restored_durability` | `0.25` | Fraction of durability restored per repair material. |
| `repair_with_other_item_cost` | `2` | Cost for combining two items of the same kind for repair. |
| `repair_with_other_item_bonus_durability` | `0.12` | Bonus durability fraction when combining two items. |
| `anvil_repairing` | `true` | Right-click a damaged/chipped anvil with an iron block to repair one stage (integrated-server owner; creative does not consume the block). |
| `anvil_break_chance` | `0.05` | Chance (0.0–1.0) that a survival anvil take wears the anvil a stage, or breaks a damaged one. Vanilla is 0.12; 0.0 never wears. `anvil_rules_enabled = false` keeps vanilla. |
| `risk_free_anvil_renaming` | `true` | A rename-only take (no right input; changed/cleared name, or a `§`-formatted name re-placed unchanged) never wears the anvil. Renaming with a repair/enchantment still wears it. |
| `renaming_supports_formatting` | `true` | `§` formatting codes are kept in renamed items and `&` codes are converted to `§` (a Workstation Showcase extension to Easy Anvils' formatting support). Also required for the `§`-name transport that stops re-placed `§` names being rewritten. |
| `log_anvil_operations` | `true` | Write anvil update/repair/refund lines to the mod's own `anvil-log.txt` (evidence trail, 120 KiB cap). `false` skips every log read/write, including the per-keystroke update lines of the rename box. |

## Compatibility

- **`easymagic` (registry): incompatible — enable only one.** Both mods keep/restore the
  enchanting table's contents and both add the re-roll button; they share the same
  engine hooks and are not supported together. If you want both the showcase and Easy
  Magic behaviour, use Workstation Showcase alone; if you only want Easy Magic, use the
  `easymagic` mod without this one.
- **`toocheap`:** overlapping anvil cost rules. They can coexist in principle (separate
  mods, different mechanisms), but they were **not tested together**; both change the
  anvil cost calculation and may compound or override each other. Recommended: keep only
  one mod responsible for anvil costs. Workstation Showcase's own rule is the Easy
  Anvils model above; `toocheap` only lifts the cap.
- **`bebpm`:** overlapping enchanting power rules. They can coexist in principle but
  were **not tested together**; both change how bookshelves are counted. BEBPM counts
  bookshelves up to 10 blocks away with no line-of-sight check, while this mod's lenient
  ring only counts the vanilla 5×5 ring two blocks out (ignoring a non-full block between)
  and adds facing chiseled bookshelves. Recommended: keep only one mod responsible for
  enchanting power.
- **Other mods that use mixins on the same engine functions:** this mod patches 16
  client functions (listed in [Development](#development)) and uses three injected
  modules. Another mod that patches the same functions with mixins could conflict; no
  other mod was tested alongside it. Mods that only use hooks (for example Silly Moves,
  which poses the player model) are not expected to conflict.
- **Resource packs, shaders and content mods:** not affected: the mod adds no blocks,
  items, models, textures or language files.
- **Requirement:** Horizon 26.3 Nightly `c666da0` and the pinned Mixins revision.

## Differences from the originals and credits

This is an **independent implementation** for Horizon 26.3 of a merged "items stay on the
workstation" experience, written for the vanilla blocks. It is not a port of any one
package, and no upstream source files were copied verbatim from the Fuzs mods.

- **Visual Workbench** by [Fuzs](https://github.com/Fuzss/visual-workbench) (MPL-2.0):
  the behaviour of leaving the crafting grid on the table, restoring it on reopen, the
  3×3 tabletop layout and displaying the items on the block. The original uses its own
  block and block entity; Workstation Showcase instead renders directly on
  `minecraft:crafting_table`.
- **Easy Magic** by [Fuzs](https://github.com/Fuzss/easymagic) (MPL-2.0): enchanting table
  item and lapis retention, offer/seed restoration, the re-roll button (1 lapis + 5 XP,
  free in creative), lenient bookshelves and chiseled-bookshelf power.
- **Easy Anvils** by [Fuzs](https://github.com/Fuzss/easy-anvils) (MPL-2.0): anvil input
  retention, the cost model, free renames, `&` formatting codes, iron-block anvil repair
  and hot-reloaded configuration.
- **`easymagic` 0.4.2 native/mixins port** by [lavoide](https://github.com/lavoide/horizon-ports)
  (MPL-2.0): the template for the earlier local Easy Magic prototype. The re-roll button
  and its sprites, the lenient/chiseled bookshelf power and their helpers in this mod are
  adapted from that work (see `NOTICE`): `src/client.rs`, the re-roll handling in
  `src/server.rs`, and `src/mixins/magic_{draw,click,power,reroll,chiseled}.rs`.
- **Workstation Showcase** combines these behaviours and adds the merged data model
  (a per-chunk attachment for all three stations), world rendering on the vanilla blocks
  (including the result display and the enchanting orbit), the drop/watch behaviour, and
  the Easy Anvils cost model as native hooks.

**No Mojang data.** The mod bundles no Minecraft data: no enchantment table, no item or
block tables, no recipes, no language files, no models or textures. The anvil cost model
reads enchantment facts (maximum level, anvil cost, supported items) from the running game
through Horizon's host API at runtime, and compatibility from the engine's own enchantment
check, so no enchantment data table is copied into the package or the repository. The
button sprites are the ones from the archived local `easymagic` port; no Minecraft
textures are included.

**Licence:** MPL-2.0 (`LICENSE`). Behaviour references, adapted code and prior art are
listed in `NOTICE`, which is kept in the package. Visual Workbench, Easy Magic and Easy
Anvils are © Fuzs, MPL-2.0; the Easy Magic 0.4.2 port is by lavoide, MPL-2.0. This mod is
not affiliated with or endorsed by Fuzs or lavoide. Horizon is an independent project;
this mod is an add-on for it.

## Limitations

- **The anvil bonus rules, the free-rename refund and iron-block repair run for the
  integrated server's owner only** (singleplayer, and by the same owner check a LAN
  host; LAN play was not tested in the test sessions). They rely on the enchantment
  registry facts read through the client host API (`host.enchantments()`,
  `host.enchantment_supports`); LAN guests are not the integrated server's owner, and a
  dedicated server has no client snapshot, so all of these rules are skipped there and
  the anvil behaves as vanilla (including an iron block click and a rename costing 1
  level). A client predicts the iron-block repair cancel only when connected to its own
  integrated server, so a modded client on an unmodded or differently configured server
  does not diverge from it. The kept/restored items and the world display do not depend
  on those facts.
- **Easy Magic has no settings in this mod:** the re-roll price (1 lapis + 5 XP, free in
  creative), the lenient bookshelf rule and the chiseled-bookshelf rule are fixed at
  upstream Easy Magic's defaults. Upstream Easy Magic 26.3 has its own configuration;
  this mod does not expose it. Hoppers and comparators do not interact with the kept
  items; the full enchantment hint list is not available.
- **Modded bookshelf providers:** the lenient rule counts the vanilla ring using the
  intermediate block's full collision shape (like Easy Magic's lenient rule) and replaces
  vanilla's `#minecraft:enchantment_power_transmitter` test; it also replaces
  `getEnchantPowerBonus`. Modded blocks with a non-1 power bonus or a custom transmitter
  tag are therefore not honoured by the lenient ring.
- **`menu.info.bookcases`:** the control-socket field now reports the local shelf power
  (lenient ring + facing chiseled shelves) for server-side enchanting menus as well
  (singleplayer included). On a LAN guest it is the guest client's own count while the
  offers come from the host; because the Easy Magic rules are fixed defaults, the two
  currently agree. This is diagnostic menu data only; the offers and clues are still the
  server's.
- **Bookshelf power is uncapped in the count:** the ring/chiseled count can exceed 15,
  while vanilla caps the bookshelf power used for offers at 15 (level costs can still go
  higher). Fifteen and thirty valid shelves give the same offers.
- **Free rename edge:** a free rename shows cost 1 level and is refunded after the
  operation, so at 0 levels the anvil cannot take the result (net cost is still 0 levels).
  The refund is tied to the exact free-rename operation the mod priced; a vanilla rename
  on a LAN guest or dedicated server, or an operation whose price merely happens to be 1
  level, is not refunded.
- **`§` names and the rename box:** on the integrated-server owner path with the rules
  and `renaming_supports_formatting` on, valid legacy `§x` codes in the rename text are
  sent as `&x` and converted back, so a `§`-formatted custom name is kept when the item
  is put back in the anvil unchanged, with a right input, edited further, or cleared.
  A `§`-formatted name re-placed unchanged on the owner path is treated as rename-only
  (and risk-free) only when a result exists (for example with a right input or edited
  text); placing a single item unchanged produces no result slot and the input keeps its
  original name. Clearing or a real `&` rename behaves as before. Outside that path — rules
  off, `renaming_supports_formatting = false`, a LAN guest or a dedicated server — the
  packet is left to Horizon's vanilla rename filter, which strips literal `§` (so
  `钻石剑Foo§a` can still become `钻石剑Fooa` there; that engine behaviour cannot be
  changed from a hook). Items whose enchantments are outside the runtime snapshot are
  merged by vanilla; their `§` transport is converted back on the vanilla result.
- **Anvil wear scope:** the configured break chance and risk-free renames run on the
  server side of the take (singleplayer's integrated server and the same LAN/dedicated
  server path; tested in singleplayer, LAN guests and dedicated servers were not run).
  "Rename-only" means no right input and a changed or cleared custom name (or a
  `§`-formatted name re-placed with no visible change); a rename done together with a
  repair or enchantment still uses `anvil_break_chance`. A remote client does not
  predict anvil wear; the server's block update sets the block. A portable station (a
  mod-opened anvil with no block) never calls the wear path here, and the pending
  rename-only note is cleared when a world stops.
- **Anvil log:** with `log_anvil_operations = true` (default) every server-side
  `anvil_update` writes a line to `horizon-mod-data/workstation_showcase/anvil-log.txt`,
  including each keystroke while typing a name in the rename box (the log file is read
  and rewritten on the main thread, capped at 120 KiB). Set `log_anvil_operations =
  false` to skip all log reads/writes; the anvil rules themselves are unaffected.
- **Old saves and old entries:** entries written before the `dim` field was added (0.1.0
  or the early prototype) are treated as part of the current dimension: they render in
  the world and keep, restore and drop normally; the missing `dim` is filled in the next
  time the entry is stored (closing/reopening the station). Entries without a `result`
  field are fine. The mod uses its own attachment and does not read or migrate
  attachments from the archived prototypes.
- **Data-pack changes and the anvil facts:** the snapshot is rebuilt whenever a tags
  update arrives (joining a server, `/reload`), so a remote client sees item-tag changes
  that alter `enchantment_supports`. In singleplayer, Horizon's client-side
  `enchantment_supports` reads the prepared base resources (and `/reload` does not
  resync data-driven enchantment definitions to the client), so a world data pack that
  changes an enchantment's `supported_items` is not reflected in the mod's cost model
  even after `/reload` or reopening the world; vanilla's result follows the server's
  registry. This is an engine/API limit, not a cached-table bug.
- **Dropping on `/setblock` or explosions** is handled by a tick-based watch: it runs
  once the chunk is loaded and a player ticks, so a removed block's items may drop on
  the next tick rather than instantly. Unloaded chunks keep their entries until loaded.
- **Dimension switching while a station is open:** if a screen is still open when the
  player changes dimension, the items go back to the inventory and the station is
  cleared — nothing is lost or duplicated. Normal closing/reopening and restarts pass.
- **Not tested:** LAN guests/multiplayer concurrency (keeping, restoring, re-rolling and
  anvil rules as a guest), dedicated servers, spectator clicks on the re-roll button (the
  code does not charge them), same-tick races between re-roll or iron-block repair and
  `/setblock`/breaking, `/fill` replacement, explosion-caused removal, other window
  sizes/fullscreen, and running together with `toocheap`/`bebpm` or other mixin mods.
  Taking a result from a `damaged_anvil` and chunk unload/reload were covered by the
  0.1.0 QA.
- **No model animation:** items are item models, not animated block models; there are no
  stack-count overlays or hopper/comparator integration.
- **Enchanting level deduction is vanilla** (`button + 1` levels and lapis), not a
  defect of this mod. See `CHANGELOG.md` / the research note for the comparison with
  vanilla 26.3.

## Verification (0.3.0)

- **Package and checker.** `cargo horizon-mod build` writes
  `target/horizon-mod/workstation_showcase.hmod` as version `0.3.0` (with the known
  direct-builder message for `[[native.mixin]]` packages after writing the package);
  `cargo horizon-mod check` reports
  `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c`,
  exact-build-only. The package carries **17 mixins, 3 modules** and the updated README
  (the CHANGELOG lives in the repository and is not embedded in the package). Its release
  asset size and SHA-256 are recorded on the release page and in the registry entry when
  published (this README is inside the package, so the hash cannot be written into it).
- **Official launcher 0.2.110, Nightly `c666da0` (isolated home).** `native-build`
  selected a `native-c666da0-…` version (`route: prebuilt`, `left_out: []`,
  `horizon_mixins: 4b21053b491513f3991272cca1898e39889de06c`, mod
  `workstation_showcase 0.3.0`), and the build log records **17 mixins patching 16
  functions** without rebuilding the game (about 21 s). No 0.2.111 run is possible while
  [horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626)
  is open (mixin packages).
- **In-game checks (same isolated 0.2.110 home, singleplayer integrated server).**
  - *OOS-1 reproduced on 0.2.0*: splitting off a 0.2.0 save, giving
    `diamond_sword[custom_name="钻石剑Foo§a"]` and `enchanted_book[stored_enchantments=
    {unbreaking:1}]`, and putting both in the anvil made the server log
    `name=Some("钻石剑Fooa")`; taking the result carried `钻石剑Fooa` (the `§a` was
    rewritten) even though the prefill/box showed the raw name.
  - *OOS-1 fixed on 0.3.0*: the same world after the version notice (`saved with 0.2.0,
    now 0.3.0`; **Open Without a Backup**) with a fresh `§a`-named sword and right book:
    the log shows the transported `name=Some("钻石剑Foo&a")`, the model keeps
    `钻石剑Foo§a`, the result and carried stack are `钻石剑Foo§a` with `unbreaking 1`,
    and the level cost is only the enchantment's 1 level.
  - *`&` rename / refund regression*: a plain sword renamed `&aRegress` shows cost 1,
    resolves to and carries `钻石剑§aRegress`, leaves level 30 → 30, and logs
    `[craft] free rename refunded 1 level`.
  - *Further edit of a formatted name*: typing `&b...` into the box of a `§a`-named
    sword kept the existing formatting, logged the `&` transport, and carried
    `钻石剑Foo§bBara` (no rewrite).
  - *Wear + risk-free*: with `anvil_break_chance = 1.0` hot-reloaded, a rename-only take
    of a formatted name left the (already chipped) anvil chipped; a following
    enchantment merge take chipped → damaged, showing the chance took effect. The
    rename-only take at level 30 stayed 30 (refund).
  - *`log_anvil_operations = false`*: after hot-reloading the key to `false`, a rename
    produced the result (`钻石剑§aNoLog`, cost 1) while `anvil-log.txt` stayed
    byte-identical (98 lines / same SHA-256 before and after).
  - Not re-run in 0.3.0: clearing the name through the control socket (the R6 QA I1
    clear-name path is unchanged; this session's key/backspace simulation did not clear
    the box), the iron-block repair (inventory slot placement blocked selecting a main-
    inventory block; code unchanged from 0.2.0), and the old `dim` save (server.rs
    unchanged from 0.2.0; R6 evidence applies).
- **Local checks.** `cargo test` runs **21 unit tests** (all pass), adding coverage for
  `parse_wear_settings` (shared comment/bool/number rules, quoted `false`, invalid
  booleans, clamp, comment), `log_anvil_operations` parsing (default/override/invalid)
  and `canonical_legacy_name` (`§A`/`§a`, visible-case preserving, `&` conversion).
  `cargo fmt -- --check` and `cargo clippy --all-targets -- -D warnings` pass.
- **0.1.0 / 0.2.0 releases are historical.** Their assets and published notes are not
  changed or re-issued; the sections below keep their publication-time evidence.

## Verification (0.2.0)

- **Package and checker.** `cargo horizon-mod build` writes
  `target/horizon-mod/workstation_showcase.hmod` as version `0.2.0`, with the known
  direct-builder message for `[[native.mixin]]` packages after writing the package.
  `cargo horizon-mod check` reports
  `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c`,
  exact-build-only. The package carries 15 mixins, 3 modules and the updated README
  (the CHANGELOG lives in the repository and is not embedded in the package). Its release
  asset size and SHA-256 are recorded on the release page and in the registry entry when
  published (this README is inside the package, so the hash cannot be written into it).
- **Official launcher 0.2.110, Nightly `c666da0` (isolated home).** `native-build`
  a `native-c666da0-…` version (`route: prebuilt`, `left_out: []`,
  `horizon_mixins: 4b21053b491513f3991272cca1898e39889de06c`, mod
  `workstation_showcase 0.2.0`), and the build log records **15 mixins patching 14
  functions** without rebuilding the game (about 20 s). No 0.2.111 run is possible while
  [horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626)
  is open (mixin packages).
- **In-game smoke (same isolated 0.2.110 home).**
  - *Old entry without `dim`*: opened a copy of a 0.1.0 save (Horizon showed the version
    notice `workstation_showcase, saved with 0.1.0, now 0.2.0`; **Open Without a Backup**)
    whose anvil entry had its `dim` key removed. The stick renders above the anvil
    immediately, the anvil restores the kept stick on open, and removing the block drops
    it. The earlier build of this same code path also covered keep/restore and drop
    before the anvil's first rewrite; the final 0.2.0 package re-checked rendering.
  - *`menu.info.bookcases`*: with 2 bookshelves around the table and a facing chiseled
    bookshelf holding 6 books, `menu.info.bookcases` reads **4** (2 ring + 2 chiseled);
    0 shelves read 0 and 2 shelves read 2. The field is the shelf power used for offers;
    the offers and clues still come from the server and change with the shelves as usual
    (in the QA run, 0 / 2 / 4 shelf power gave `[2, 5, 7]` / `[3, 7, 9]` / `[3, 7, 12]`
    for that item and seed), and reopening the same layout keeps them.
  - *Anvil rules regression*: sword `[sharpness 5, repair_cost=63]` + book
    `[unbreaking 3]` still gives cost **22** and the merged sword at 0.2.0.
  - *Free-rename refund*: a plain diamond sword renamed `&aExcalibur` shows cost 1 in
    survival, resolves to `钻石剑§aExcalibur`, and taking it at level 30 leaves level 30
    (the 1 level is refunded once by the ticket; the log records
    `[craft] free rename refunded 1 level`).
  - *Iron-block repair*: a damaged anvil right-clicked with an iron block becomes
    chipped; survival consumed one block (2 → 1), creative advanced the anvil with the
    block count unchanged (1 → 1, log `creative=true`).
  - *Data-pack `/reload`*: the snapshot is rebuilt on the tags notice (verified in a
    diagnostic build); the singleplayer client-API limit for `supported_items` changes is
    described under [Limitations](#limitations).
- **Local checks.** `cargo test` runs **19 unit tests** in `src/anvil_rules.rs` (all
  pass): default/override/invalid/clamp config parsing, quoted comments, unknown and
  forward-compat keys, `apply_prior_work_penalty` (`limited`/`vanilla`/`none` and the
  per-step cap), `free_rename_cost` and its scopes, `increased_repair_cost` (including
  saturation), `apply_formatting` (full code table, case, `&&`, trailing code), `clean_patch`,
  `tag_u32`, `set_level`, `repaired_block`, `is_blank`, `runtime_signature`,
  `price_free_rename`, the free-rename ticket match/claim rules and the session/logout
  reset. `cargo fmt -- --check` and `cargo clippy --all-targets -- -D warnings` pass.
- **0.1.0 release is historical.** The published `0.1.0` asset (95,545 B, SHA-256
  `6f7bc48a…`) and its release page/notes are unchanged and are not re-issued; the
  0.1.0 section below keeps its publication-time evidence. The registry submission and
  its checksum are updated separately when a release is cut.

## Verification (0.1.0)

- **Package and checker.** `cargo horizon-mod build` produces
  `target/horizon-mod/workstation_showcase.hmod`. Because the package contains mixins,
  the direct builder prints its known
  `uses game-modifying native features ([[native.mixin]]) which are not yet supported by direct cargo horizon-mod build`
  error after writing the package; the package itself is complete and the official
  `cargo-horizon-mod` at Horizon `c666da0` checks it as
  `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c`,
  exact-build-only. `cargo horizon-mod check` on the package passes. The launcher's
  native build compiles and applies the mixins (not the direct builder).
- **Official launcher 0.2.110 (Nightly `c666da0`).** Staged into an isolated official
  launcher home, validated and native-built by the launcher (a `native-c666da0-...`
  version; the build recorded the pinned Mixins revision as its `horizon_mixins`,
  `left_out: []`, and 11 mixins patching 10 functions applied), and run in a test world. The
  official-build captures in `screenshots/` show the crafting table kept and restored
  across close/reopen (`06`), the three stations displayed in the world (`14`), the anvil
  cost rule at 22 levels (`09`) and back to vanilla 66 with the rules disabled (`11`), the
  enchanting screen with the re-roll button and its tooltip (`08`) and with bookshelves
  (`13`), and a broken station dropping its kept items (`12`). The repository was not
  public yet, so the launcher used its staged-source path; `Add from GitHub` is the same
  path once the repository and release exist. The 0.2.111 limitation for mixin mods is
  described under [Install](#install).
- **Development-build evidence (Horizon `7da7e25c`).** The full feature set was verified
  on an earlier local build and recorded in the workspace review set: keeping, restoring
  and dropping for all three stations; persistence across relog/restart; the third-round
  rendering (floating/spinning workbench and anvil items, the higher orbiting enchanting
  items, the result display and its removal when taken); the Easy Anvils rule matrix
  (cost 22 vs 66, hot reload, free rename, `&` codes, iron-block repair); and the Easy
  Magic matrix (re-roll button states, payment and level drop, new seed/offers, lenient
  and chiseled bookshelves, the 0–15 power table). The third-round close-ups (`02`–`05`)
  and the empty-after-break view (`10`) are from that build.
- **Local checks.** `cargo test` (no unit tests in the crate yet), `cargo fmt -- --check`
  and `cargo clippy --all-targets -- -D warnings` are configured in
  `.github/workflows/ci.yml`; the Actions run for the release commit is the record.
  `CHANGELOG.md` lists the release's known issues.

## Building

Requirements: Rust (the pinned Horizon SDK toolchain is provided through
`cargo-horizon-mod`), `cargo-horizon-mod` installed from the exact Horizon commit pinned
in `horizon-mod.toml`, and network access for the first SDK fetch. The launcher's
native-build is what builds the mixin hooks against the game.

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon \
  --rev c666da0ce8ba97d5542e9d321d40f9df10455e29 cargo-horizon-mod

cargo horizon-mod build
# known, expected message for a mixin package while still writing the .hmod:
#   error: workstation_showcase: uses game-modifying native features ([[native.mixin]])
#          which are not yet supported by direct `cargo horizon-mod build`
cargo horizon-mod check target/horizon-mod/workstation_showcase.hmod
```

Then install the `.hmod` from GitHub or the launcher's native build. `horizon-mod.toml`
pins `game = "26.3"`, `horizon = "c666da0..."` and `mixins = "4b21053b491513f3991272cca1898e39889de06c..."`; the package is
exact-build-only because of the mixins. `Cargo.toml` depends on `horizon-mod-api` under
`.horizon/sdk/` (fetched by `cargo-horizon-mod`, gitignored).

The repository's `.github/workflows/ci.yml` runs the format, clippy and test steps, the
build (tolerating only the known mixin-packaging error above, then requiring the `.hmod`
to exist) and `cargo horizon-mod check` on the package. It cannot run the launcher's
native build, which needs the Horizon game; the in-game evidence in `screenshots/` comes
from the official launcher.

## Development

- **Pins:** `horizon = c666da0ce8ba97d5542e9d321d40f9df10455e29`,
  `mixins = 4b21053b491513f3991272cca1898e39889de06c`, `game = "26.3"`,
  `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`.
- **Source layout:**

  | File | Role |
  |---|---|
  | `src/lib.rs` | `Hooks` entry point; delegates the Easy Anvils hooks and client/config lifecycle hooks to `anvil_rules` |
  | `src/server.rs` | Injected module `workshow` in `lan_stations.rs`: chunk attachment, keep/restore/drop/watch, world rendering and re-roll handling |
  | `src/client.rs` | Injected module `magic_client` in `stations.rs`: re-roll button, lenient and chiseled bookshelf power, the server-side `bookcases` count |
  | `src/anvil_rules.rs` | Easy Anvils rules: cost model, free-rename refund ticket, `&` formatting, iron-block repair, hot-reloaded config, runtime enchantment snapshot and its lifecycle |
  | `src/wear_config.rs` | Injected module `ws_config` in `native_configs.rs`: reads `anvil_rules_enabled`, `anvil_break_chance` and `risk_free_anvil_renaming` through the mod's `parse_wear_settings` for the anvil-wear mixins; holds and resets the rename-only note |
  | `src/mixins/*.rs` | 17 helper bodies for the mixins below |

- **Modules (`[[native.module]]`):** `workshow` → `horizon_client::game::lan_stations.rs`;
  `magic_client` → `horizon_client::game::blocks::stations.rs` (module path
  `crate::game::stations::magic_client`); `ws_config` →
  `horizon_client::game::modding/native_configs.rs` (module path
  `crate::game::native_configs::ws_config`).
- **Mixins (`[[native.mixin]]`, 17):** `lan_anvil_note` (HEAD `lan_station_combined`),
  `anvil_used_head` (HEAD `anvil_used`), `wear_reset_on_server_stop` (HEAD
  `native_configs_server_stop`), `anvil_rename_keep_formatting` (MODIFY_VARIABLE `name`
  STORE in `remote_anvil_rename`), `craft_keep` (HEAD `lan_crafting_removed`),
  `craft_open` (HEAD `lan_open_crafting`, cancellable), `station_keep` (HEAD
  `lan_station_closed`), `station_restore` (HEAD `lan_send_station_as`), `watch` (HEAD
  `guest_pickups`), `render` (HEAD `block_item_display_geometry`), `magic_draw` (HEAD
  `draw_station`, cancellable), `magic_click` (HEAD `station_click`, cancellable),
  `magic_power` (HEAD `count_bookshelves`, cancellable), `magic_reroll` (HEAD
  `lan_station_button`, cancellable), `magic_bookcases` (HEAD `station_changed`),
  `magic_bookcases_data` (HEAD `remote_station_data`), `magic_chiseled` (RETURN
  `count_bookshelves`).
- **Data:** chunk attachment `workstation_showcase:showcase`, synced; NBT list of
  `{pos, kind, dim?, items: [{slot, item}], result?}`; `result` is only a display
  snapshot. `dim` is omitted for entries from 0.1.0/early prototypes until the entry is
  stored again, and an absent/empty `dim` counts as the current dimension.
- **Runtime enchantment API:** the anvil cost model reads each enchantment's maximum
  level, anvil cost and supported items from the engine through the host API
  (`host.enchantments()`, `host.enchantment_supports`, `host.enchantments_compatible`)
  at runtime. No enchantment table, JSON data or Mojang data is bundled. (An early
  development prototype used a generated static table; it was removed, and the package
  must not contain an `enchant_data.rs` file.) The supported-items snapshot is rebuilt
  when the `(id, max_level, anvil_cost)` signature changes and whenever a tags update
  arrives (`tags_updated` marks it stale), and is dropped when leaving the world.
- **Config:** `config/workstation_showcase-server.toml` (world override in
  `serverconfig/`), hot-reloaded; anvil operations are logged to the mod's own data file
  for testing.

## Screenshots

All captures are real in-game screenshots taken with `horizon-ctl screenshot` in isolated
test worlds. They show the vanilla game world and the vanilla station screens, which is
normal for mod screenshots; no third-party mod assets are bundled in this repository.
They were taken on the 0.1.0 and development builds; 0.2.0 does not change the visuals.

| File | Shows |
|---|---|
| `screenshots/01-three-stations.png` | The three vanilla stations with kept items displayed on them (workbench grid, anvil, enchanting table). |
| `screenshots/02-crafting-table.png` | Crafting table 3×3 items floating/spinning on the tabletop. |
| `screenshots/03-anvil-and-enchanting.png` | Anvil items and the higher, orbiting enchanting-table item and lapis. |
| `screenshots/04-enchanting-orbit.png` | Enchanting table close-up in the third-round orbit layout. |
| `screenshots/05-result-on-table.png` | Crafting result (iron pickaxe) floating above the table while the inputs are kept. |
| `screenshots/06-crafting-gui.png` | Crafting screen with the kept 3×3 grid restored on reopen (official 0.2.110 build). |
| `screenshots/07-anvil-gui.png` | Anvil screen with kept inputs, recomputed cost and result. |
| `screenshots/08-enchanting-gui-reroll.png` | Enchanting screen with the re-roll button and its tooltip (official 0.2.110 build). |
| `screenshots/09-anvil-cost-22.png` | Anvil cost rule: 22 levels where vanilla says "Too Expensive!" (66) (official 0.2.110 build). |
| `screenshots/10-empty-after-break.png` | World after breaking the stations: no leftover display, only dropped items. |
| `screenshots/11-anvil-rules-off-66.png` | The same repair at 66 levels ("Too Expensive!") after switching the anvil rules off in the config (official 0.2.110 build). |
| `screenshots/12-break-drop.png` | Breaking a station: the kept items drop at the block (official 0.2.110 build). |
| `screenshots/13-enchant-bookshelves.png` | Enchanting screen with bookshelf power applied (official 0.2.110 build). |
| `screenshots/14-world-three-stations.png` | The three stations with items displayed, seen in the official 0.2.110 build. |

<p align="center">
  <img src="screenshots/01-three-stations.png" width="380" alt="Three stations with kept items">
  <img src="screenshots/04-enchanting-orbit.png" width="380" alt="Enchanting table orbit">
  <img src="screenshots/05-result-on-table.png" width="380" alt="Result displayed above the crafting table">
  <img src="screenshots/08-enchanting-gui-reroll.png" width="380" alt="Re-roll button">
</p>

## Licence

**MPL-2.0** — see `LICENSE`. `NOTICE` keeps the attribution to Visual Workbench, Easy
Magic and Easy Anvils (Fuzs, MPL-2.0) and the Easy Magic 0.4.2 port (lavoide, MPL-2.0),
and describes which files are adapted from the archived local port. No Minecraft code,
assets or data are included. Minecraft is a trademark of Mojang Synergies AB / Microsoft.
