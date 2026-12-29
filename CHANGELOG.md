# Changelog

## [Unreleased]

### Added

- Desktop — Reorder boon and Hammer goals with the controller or on-screen controls. Browse Core, Support and Fits, preview swaps, and jump straight to Save & use.

- In-game — Account for HP after a Chaos gate and usable Magick after Prime. Shop advice compares up to 32 offers and groups duplicate recovery effects. Update the optional SteamOS observer to 0.1.4 for shield reservation values.

- Desktop — Load Echo, Hex, Path of Stars, god and resource artwork from your installed game. Include Chaos effects in loadouts and hide internal display helpers. Rebuild private artwork caches to update standalone viewers.

- Desktop — Focus Run History on key events. Cycle filters with R3, move between rooms in analysis, and jump from the resource chart or a room heading to its recording. Back closes analysis without losing the selected event.

- Desktop — Toggle Run History analysis with L3. Review health, Magick, room totals, likely purchases and recommendations recalculated at the cursor.
- Desktop + In-game — Show relative exit and shop positions, Well prices, paired Chaos offers, Pom levels and temporary effects. Revealing Chaos exits is optional and disabled by default.
- In-game — Weigh recent damage, protection, elemental requirements and Magick use. Compare baskets of affordable items and keep emergency protection first.
- In-game — Record live events from the optional SteamOS observer. Update the observer and Bridge together.

### Fixed

- In-game — Read the last complete observer frame before the Bridge exits, including when a pick arrives just before shutdown.

- In-game — Recover complete events from interrupted recordings. Retain rapid health and armor changes, separate restored runs, and match early offers to the next checkpoint before recording them.

- Desktop + In-game — Separate raw damage, gate payments and capped attacker totals. Report usable Magick and identify chain lightning, Ω blades and urn damage.
- Desktop — Preserve recorded recommendations when the game promotes rarities in a saved choice. Match immediate picks even after the menu closes.

- Desktop — Show Keepsake icons and distinguish Max Health and Max Magick increases in Run History. Refresh older private caches on viewers without a game installation.
- Desktop + In-game — Use game artwork for supported room rewards and preserve icon proportions.

- Desktop — Size the Hades II Dock icon consistently with Ravenswatch on macOS.

- In-game — Clear Mac offers after a confirmed pick even while the menu is closing.

- In-game — Keep the overlay hidden at startup and in the Crossroads. Expired Mac telemetry no longer shows build targets from a previous checkpoint.
- In-game — Restore map discovery on Mac by staging real directories. Unsupported volumes use checkpoint mode.

### Changed

- Desktop — The Hades II viewer now opens on Run History, even when the game is closed or you have no recordings yet.

- Desktop + In-game — Match Mac events to the room and pick history. Launching to the title screen alone no longer records a pre-existing checkpoint.
- In-game — Consider a second Hammer when another build target is available. Weigh healing against remaining health and price, and recommend restoring a missing Death Defiance when the Mac game reports a charge available to buy.

- Desktop — Browse searchable runs and local favorites on the left in Run History. Select **Game saves** for local save history. The Buddy 0.3.0 layout shows Aspect icons from your game, the build below the timeline and events on the right.

- Desktop — The Mac plugin runs as a single native executable and reads Hades II checkpoints directly.

- Desktop + In-game — Use Caesar Dressing for headings and prefer a locally installed P22 Underground SC Heavy for body text and overlay advice. Both platforms work without the optional font.
- Desktop — Browse General, Connections and Hades II separately in Settings. Use triggers to switch sections and the D-pad to move or adjust values. Each section remembers the selected row. Find Copy launch command under Hades II.

### Added

- Desktop + In-game — Rank supported boons, Poms and Hammers with observed damage sources, build goals and defensive needs. The Mac overlay can estimate the effect of stacking and range from observed hits.
- Desktop — See damage by source and incoming damage at each recorded moment. Matched choices retain their original pre-pick advice.

- Desktop — Scrub recorded events, play at two speeds and bookmark moments locally. Filter the list to offers and compare suggestions with your picks. D-pad Up and Down jump between menus, Left and Right step through events, and triggers switch runs.

- In-game — See live boon, Pom, Hammer, shop and exit choices on Mac. Buddy reads a temporary script copy at launch and leaves the Steam installation intact.
- Desktop — Review event-time advice, gold, rerolls and Death Defiance changes from the Mac Bridge in local and shared recordings.

- Desktop + In-game — See saved health and Death Defiance charges. Run History also shows charges used in the room when recorded.

- In-game — Follow build and Hammer targets in a click-through Mac overlay and review the last recorded boon selection with local artwork.
- Desktop + In-game — Start the recorder from Steam with Buddy Bridge and use Buddy’s existing network service. See the saved reward pool and partial exit information where available.

- Desktop — Choose a trusted Buddy device in the header before its first Hades II recording arrives. Follow its latest night or stay on a specific replay.
- Desktop + CLI — Use a private boon icon cache on personal viewers without a complete game installation. Check device names and Hades II access with `--peers list`.

- Desktop — Detect Hades II launches on Mac and SteamOS for Buddy’s optional Auto-start setting.

- In-game — Show checkpoint goals with the SteamOS launch wrapper. The optional profile observer checks world shop prices and remaining rerolls before advising.
- Desktop + In-game — Send a saved overlay path to an approved gaming device with a separate permission for changes.

- Desktop + In-game — Filter by weapon, Aspect and god, save personal builds, choose from three contextual suggestions and use your selected path for matching advice.
- Desktop + CLI — Import supported BrokenBuilds links or Buddy JSON. Browse, build and type with a controller on macOS and SteamOS.

- Desktop + CLI — Record checkpoint segments with a headless game launcher and follow personal devices in Run History. Use Connections to approve Hades II sharing independently.

- Desktop + CLI — Find boon and Hammer icons in the installed game, show them in Builds and Run History, and check local art with `--check-art`.

- Desktop + CLI — Read local Hades II checkpoints on macOS and SteamOS. Separate archived nights from current progress and preserve missing choices.
- CLI — Inspect, export or follow the newest profile without changing the game or its saves.
- Desktop + CLI — Compare doors, boons, Hammers, Poms and shop choices across 24 Aspect plans. Review recorded offers without using future picks.
- Desktop — Browse an interactive build planner, compare two rewards and search Run History by weapon or Aspect. Includes native Buddy window, picker theme and original lunar artwork.
- In-game — Test an optional SteamOS observer for ordinary visible exits and choice screens with an existing Hell2Modding profile. The native checkpoint reader remains independent.

### Fixed

- Desktop — Include devices with confirmed Buddy pairings in other games. Recording access still requires separate consent.

- Desktop + In-game — Read the equipped Aspect and boons from the hero when the trait cache omits active items. Skip build targets that would displace a held core boon.

- Desktop + In-game — Keep completed nights out of live recordings and overlay targets, even when the save retains the final state. Selecting a local night exits peer playback.
