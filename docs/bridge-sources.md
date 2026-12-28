# Hades II Bridge sources

Checked 2026-12-28 against native macOS Steam build 25481925, Buddy SDK 0.2.0 and Hades II plugin alpha.6.

## Which data reaches Buddy?

| Source | Available evidence | Limits |
| --- | --- | --- |
| Game checkpoints | The Rust reader decodes local `ProfileN.sav` and `ProfileN_Temp.sav` on both platforms. It records changes to the current night and identifies explicit picks. | A saved menu is historical. Checkpoints can lag gameplay. A cloud update can look like new activity. |
| SteamOS profile observer | [Our Lua adapter](../observer/main.lua) reads the game's menu buttons, visible reward previews, store objects, held traits, gold and reroll information. [Rust](../src/bridge.rs) ranks the offers and returns a hint for that revision. | Tested with scripted game callbacks. Placement, input compatibility and event timing still need a live profile test. |
| Paired viewer | The Buddy SDK replicates granted Hades II recording segments and archives. | A paired device receives checkpoint history. The current local observer exchange does not stream every pending menu to the viewer. |
| Diagnostic log | [Supergiant support](https://www.supergiantgames.com/faqs/hades-ii/) documents diagnostic files. | No verified sequence for complete offers, changed choices, closure or purchases. Do not infer a live menu from a room name. |

## Other implementations

- [Argus desktop](https://github.com/bmilojkovic/argus-h2-app#readme) watches save changes. Its author reports updates around chamber exits. The separate [Argus game mod](https://github.com/bmilojkovic/argus-h2-mod/blob/a754c424912dd82239f8b0e0313d40c51c791088/doc/TECH_README.md) wraps `LeaveRoom` and sends a snapshot to a Python companion. That event is useful for reconciliation after leaving a room. It comes too late to advise which exit to take.
- [Boon Advisor](https://github.com/coyh0/Hades-II-Boon-Advisor/blob/18f04279e6aa524d85d7350d52dd348df5f34f34/src/main.lua#L567-L602) lets the game build buttons first, observes the resulting choices and handles individual upgrades. Its [technical notes](https://github.com/coyh0/Hades-II-Boon-Advisor/blob/18f04279e6aa524d85d7350d52dd348df5f34f34/docs/TECHNICAL_ANALYSIS.md) distinguish final button order from earlier candidate generation. Do not invoke reward generation to predict future choices.
- [Hell2Modding](https://github.com/SGG-Modding/Hell2Modding/blob/a80069739d1333591c7ddfb89b606d9101bd31f4/README.md) provides the game-side runtime. ModUtil supplies function wrappers. [r2modman on Steam Deck](https://sgg-modding.github.io/Hades2ModWiki/docs/installing-mods/steam-deck) chooses the profile and passes launch arguments. A manager by itself supplies no offer data. Keep its profile, Proton overrides and arguments intact.
- The [Mac installation guide](https://sgg-modding.github.io/Hades2ModWiki/docs/installing-mods/mac) describes the Windows build through CrossOver. Hell2Modding lacks native Mac support. The guide warns about ImGui compatibility. Do not label that route as native support.
- [Mod Importer](https://github.com/SGG-Modding/ModImporter/blob/8bda3bbefdc165afc4485db1158a87715b2524b0/modimporter.py#L85-L93) recognizes Hades II and targets `Scripts/RoomLogic.lua`. Its [installation logic](https://github.com/SGG-Modding/ModImporter/blob/8bda3bbefdc165afc4485db1158a87715b2524b0/modimporter.py#L726-L832) edits files and maintains backups. That does not establish a working native loader or a supported outbound data channel. Nothing in Buddy modifies these files.

## Evidence from the installed game

All 13 function names wrapped by our current observer were present in the Mac game's Lua files. This is a static check. The native app does not thereby provide the loader globals, file I/O or ImGui used by our observer.

| Decision | Local evidence | Validation needed |
| --- | --- | --- |
| Boon, Hammer, Pom | `UpgradeChoiceLogic.lua` builds choices in `CreateBoonLootButtons` (line 113). Selection calls `LogUpgradeChoice` (991), which appends history and skips blocked entries (1160 onward). | Compare actual button data after creation, including single-button changes, disabled rows, replacement and close. A saved pick cannot reconstruct blocked rows. |
| Reroll | The same script sets button availability and cost around lines 250–267 and rebuilds options in `RerollBoonLoot` (707). | Clear old advice before the reroll. Require the current cost, budget and stable replacement choices. |
| Door | `RewardPresentation.lua` creates previews. `RoomLogic.lua` marks doors ready and checks extra requirements on use. | Check readiness, special requirements, hidden rewards, rerolls and exits taken by another character. Suppress ambiguous or inaccessible routes. |
| Shop | `StoreLogic.lua` populates spawned item IDs and costs. The game reconciles them against live obstacles and loot. | Recompute after purchases or gold changes. Ignore unknown currencies and missing objects. |

## Recommended next experiment

Follow the [Ravenswatch Bridge lifecycle](https://github.com/buddy-kit/mod-ravenswatch#readme). A single game-scoped Rust process should own recording, peer service and the HUD, with the desktop free to disconnect. Feed each consumer the same validated observations. Skip stale startup saves, archive on game exit and preserve the game's exit status even if the HUD fails.

1. Test the existing [observer](../observer/README.md) on SteamOS in a disposable r2modman profile. Begin with one boon menu, a reroll and a confirmed selection. Compare the order against the later checkpoint. Test with the viewer closed and with a second UI mod enabled.
2. On native macOS keep the checkpoint reader independent. Before designing a live adapter, establish that a reversible, isolated Lua test can report a harmless event outside the game through an available channel. Verify unloading, updates and coexistence before considering use on a real installation. Stop if that requires changing the player's installed game or weakening platform protections.
3. For paired live choices, add explicit session and revision identifiers, expiry, close and confirmation events with the same per-game permissions. Keep transient offers separate from confirmed replay history. Never use a previous session's response.

Run `cargo test --locked` and `lua tests/observer.lua "$(mktemp -d)" "$PWD/target/debug/hades2-buddy"` for offline coverage after building the CLI. Keep the temporary directory isolated and remove it after the test.
