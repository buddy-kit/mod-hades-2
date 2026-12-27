# Hades II investigation

Design proposal, 2026-12-26. No live capture has been verified. The first experiment should answer whether a trustworthy **door → boon → actual pick** timeline is possible. Use one Underworld route, the Witch's Staff with the Aspect of Melinoë and the [pinned Duo example](../README.md). Let the player choose the goal manually until Codex pins can be observed reliably.

## Start with the choice

| Moment | Advice and evidence required |
| --- | --- |
| Start or resume | Confirm route, weapon, Aspect, owned boons, active Arcana, Keepsake and relevant Vows. Track the player's goal separately. Unknown unlocks must never become assumed prerequisites. |
| Exits become usable | Compare two or more distinguishable, available reward previews. Explain one trade-off using the current build. Reconsider after a reroll, purchase, reward pickup or lost exit. Never expose a hidden reward, future offer or seed. |
| Boon list settles | Evaluate the actual options, including rarity, replacements, disabled options and remaining rerolls. Show a short reason and a fallback. Clear on reroll, selection or close. Confirm acquisition independently. |
| Later experiments | Rank Hammers against the weapon and attack pattern, Poms against upgradeable boons, shops against gold and health, and Keepsakes at region changes. Test Surface, hub and Fields choices separately. |
| Run ends or capture stops | Review offered, suggested and taken choices side by side. Mark gaps and unconfirmed results. A disconnect is insufficient evidence of defeat. |

Build rules should describe goals, alternative prerequisites, incompatible slots, useful pivots and when to give up on the plan. Track prerequisites met separately from the chance to receive a boon. Start with hand-written, deterministic rules checked against the installed build. Keep references and verification dates with the rules. Skip unsupported modded effects. A player prioritizing survival or resource collection may reasonably take a different door.

## How to get the data

Keep the recorder, rules, archive and UI in a standalone Rust executable. The source of observations is replaceable. Buddy's own plugin API is independent of any game-side loader.

| Candidate | Evidence and limits | Experiment |
| --- | --- | --- |
| Vanilla log and copied save | [Supergiant support](https://www.supergiantgames.com/faqs/hades-ii/) documents a diagnostic log. [hades2-tools](https://github.com/jakobhellermann/hades2-tools/tree/df92731d668f5f2524df23567f5dcf6c288b4c0b) has an MIT-licensed Rust parser at a pre-1.0 revision. Neither establishes current live offer coverage. | Start here. Compare update times and available fields with visible choices. Work on stable copies only. If only accepted picks survive, use them for history and label missing alternatives unknown. |
| Standalone screen observation | A player-visible menu limits spoilers. Small icons, occlusion, text languages and partial views can make this unreliable. | Test local, opt-in recognition on a fixed boon menu before moving doors. Discard frames after processing. Suppress ambiguous results. |
| Optional Lua observer | [Argus](https://github.com/bmilojkovic/argus-h2-mod) reports loadout and pins on room transitions. [Boon Advisor](https://thunderstore.io/c/hades-ii/p/Coyh0Mods/Hades_II_Boon_Advisor/) demonstrates advice during a choice. Neither proves accurate live door timing. | If permitted and needed, export only the visible choice state through a bounded local stream. Test with the viewer absent. Keep all scoring in Rust. |

The [community wiki](https://sgg-modding.github.io/Hades2ModWiki/docs/in-game-definitions/globals/scripting-functions/RunLogic/ChooseNextRoomData) describes room generation. Generation alone would disclose too much. Investigate [reward presentation](https://sgg-modding.github.io/Hades2ModWiki/docs/in-game-definitions/globals/scripting-functions/RewardPresentation/CreateDoorRewardPreview), [exit unlocking](https://sgg-modding.github.io/Hades2ModWiki/docs/in-game-definitions/globals/scripting-functions/RoomLogic/DoUnlockRoomExits), [door rerolls](https://sgg-modding.github.io/Hades2ModWiki/docs/in-game-definitions/globals/scripting-functions/InteractLogic/AttemptRerollDoor) and [boon buttons](https://sgg-modding.github.io/Hades2ModWiki/docs/in-game-definitions/globals/scripting-functions/UpgradeChoiceLogic/CreateBoonLootButtons). These are leads for testing. A function name cannot establish visibility, order or successful completion.

## Permissions and installation

The language choice alone does not resolve rights. [Steam's agreement](https://store.steampowered.com/agreement/?l=english) restricts copying, reverse engineering and unauthorized modification, subject to its exceptions and applicable law. Where relevant, [EU Directive 2009/24/EC, Articles 1 and 4–6](https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX%3A32009L0024) distinguishes ideas from expression and sets conditions for observation and interoperability. [Supergiant's video policy](https://www.supergiantgames.com/blog/policy-on-lets-play-videos/) addresses video use. I found no blanket permission for a game-code port.

Write original advice from verified observations. Avoid porting game scripts, replicating reward generation or bundling extracted data, art, fonts or text. Check the actual store and game terms, third-party notices and any competitive restrictions before distributing an adapter. Seek permission for unresolved uses. A loader's license covers its own code.

If needed, publish the observer separately for [Hell2Modding](https://github.com/SGG-Modding/Hell2Modding) through a [Thunderstore/r2modman profile](https://sgg-modding.github.io/Hades2ModWiki/docs/installing-mods/getting-started). Let the manager own the loader and launch settings. Test a clean profile, a second UI mod, changing profiles and disabling Buddy. Avoid a second loader or overwriting Steam options. Test [Steam Deck](https://sgg-modding.github.io/Hades2ModWiki/docs/installing-mods/steam-deck) independently of Windows. Plan for a [native Mac](https://sgg-modding.github.io/Hades2ModWiki/docs/installing-mods/mac) viewer even if loader-based capture is unavailable there.

## Buddy boundaries

- Proposed ID `hades2`, plugin API 1. Later add `plugin.json`, the side-effect-free `--buddy-plugin-info` probe, hosted UI and `scripts/build-plugin.py`. Use the shared shell and settings. Verify each capture and HUD backend separately from the four desktop package builds.
- Record local run ID, session, sequence, source, game build, schema, decision ID and revision. Keep offered, taken and confirmed states distinct. Store the reason and rule revision alongside observations. Invalidate old revisions immediately. Resume from a fresh snapshot and preserve uncertain gaps.
- Local history first. No friends, presence, party, AI or automatic uploads. Consider opt-in Deck-to-desktop history via Buddy's paired devices later, with game-specific grants. Keep saves, raw logs and screen captures private.
- Take visual cues from [Supergiant's Hades II page](https://www.supergiantgames.com/games/hades-ii/). Try ink violet `#171629`, ivory text `#F4F0DF`, mint focus `#79E5BC`, lavender secondary details `#C1AAF7` and gold goal markers `#EDC77B`. Use original shapes and explicit labels. Keep danger and health distinct. Test a single passive line outside the choice area on Deck, in English and Russian. Hide during combat.

## First playtest and decision

Compare time-stamped observations with human labels for preview shown, exit usable, reroll started, replacement visible, menu open, pick, close and room transition. Include a single exit, duplicate rewards, an [NPC taking an exit](https://sgg-modding.github.io/Hades2ModWiki/docs/in-game-definitions/globals/scripting-functions/EncounterLogic/NemesisTakeRoomExit), suspend/resume and a lost feed. Replay the same cases offline, including duplicates and late events.

Proposed pilot target across 20 eligible decisions per feature: at least 18 correct and timely choice sets, zero hidden or stale suggestions, and 95th-percentile display delay under 250 ms from stable visibility. Measure frame times with Buddy on and off. Check that the player can read the advice before acting and the game remains playable if Buddy exits. This small pilot screens for feasibility only.

Ship door guidance only where identity, visibility and timing hold up. If only menus pass, start with boon advice. If neither passes, start with an offline build planner and any verified history. Preserve the same observations and scoring model across those outcomes.
