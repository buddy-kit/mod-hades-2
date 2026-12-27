# Adding a game to Buddy

Use this checklist before the [Buddy plugin development guide](https://github.com/buddy-kit/buddy/blob/main/docs/plugin-development.md). Keep the findings with the game until another integration needs the same code.

| Question | What to establish before building |
| --- | --- |
| Who is playing and what are they deciding? | Write one real choice, its alternatives, the player's goal, one useful sentence and one case where Buddy stays quiet. Compare with the game's own UI and existing tools. |
| Which sources can we use and distribute? | Check game and store terms, mod policy, competitive rules, dependency licenses and rights to data, fonts, translations and artwork. Record provenance separately for each. |
| What can we observe in time? | Map each feature to the minimum fields, evidence source, arrival time, confidence and invalidation event. Separate live offers, accepted choices and post-run reconstruction. Prefer the least invasive sufficient source. |
| What constitutes one run? | Define identity across profiles, restarts, suspension, reconnects and devices. Preserve gaps, unknown outcomes and partial captures. Decide which data needs retention, export or deletion. |
| What makes advice credible? | Version rules by game build. Account for unlocks, goals, difficulty, costs, conflicts and mods. Separate known facts from heuristics. Record the explanation and test against what was known at that moment. |
| Where does advice belong? | Choose desktop, second screen, passive HUD or review only. Check game focus, controller navigation, handheld legibility, localization, spoilers and accessibility against real scenes. Set a latency and frame-time budget. |
| Which services add value? | Decide independently on local history, own-device sync, friends, live presence, reports and AI. Give each a data scope and consent model. Verify the offline path. |
| How will it survive updates? | Track game, adapter, rules, recording schema and Buddy API versions separately. Test clean install, upgrade, coexistence, rollback and removal. Unknown versions should disable affected features while preserving play and archive access. |

## Evidence before release

1. Compare a timestamped play session with the event trace. Measure missed, stale and incorrect advice as well as how often advice was possible. Ask a player whether the explanation changed or clarified a decision.
2. Replay small, sanitized fixtures without the game. Include changed offers, out-of-order events, missing data and interrupted runs. A replay of the same observations and rules should yield the same advice.
3. Exercise standalone and Buddy-hosted modes. Record support separately for the viewer, capture, overlay and installation on each platform. Verify the packaged plugin's identity probe has no side effects.
4. Follow [Buddy's release contract](https://github.com/buddy-kit/buddy/blob/main/docs/Plugin-Releases.md) for SDK pins, native builds, checksums and catalog admission. Document who rechecks the integration after a game patch.

## What to borrow

[Dota 2](https://github.com/buddy-kit/mod-dota) separates live Game State Integration observations from replay analysis. [Ravenswatch](https://github.com/buddy-kit/mod-ravenswatch/blob/main/BUDDY-PLUGIN.md) separates capture from viewing and can follow a recording on another device. Reuse these boundaries. Each game still needs its own evidence that its collector works and its advice helps.
