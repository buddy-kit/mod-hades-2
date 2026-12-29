# Build decisions

Run `hades2-buddy --plans` to see the 24 presets. Each is a strategy for one Aspect. Select it deliberately for a hypothetical build. Recordings must match the Aspect for automatic advice. The first two groups of each Duo plan are alternative prerequisite sets. The remaining groups are supporting picks. Owning the prerequisites never guarantees an offer.

The advisor uses hand-written priorities. Check the in-game Codex for current Duo prerequisites.

### Resource decisions

The advisor reserves emergency healing and revives first, then compares affordable baskets with at most one purchase per effect. Its priorities are estimates. A Chaos gate needs a known payment, more than half health after payment and a remaining Death Defiance. For supported Prime boons the advisor compares reservation costs against usable capacity, even if current Magick is low.

## Compare choices and replay runs

```sh
hades2-buddy --advise tests/door.json
hades2-buddy --replay /path/to/fixtures/*.run-record.json
```

The first command also accepts JSON on stdin. Set kind to boon, hammer, door, pom or shop. Use visible IDs only. Supply held IDs, any known replacement in replaces, blocked flags and optionally rarity. Health is [current, maximum]. Shops require gold and a prices array in offer order. The result includes a zero-based index and reason. Null means abstain. A player can prefer survival, farming or another strategy. No gameplay input is sent.

The second command reads [Run Planner v1 fixtures](https://github.com/maybe-adamant/RunPlanner/tree/4e5b69ef220a3f664899290e532a85d67254d491/packages/run-import/test/run-record/fixtures). It scores each screen before applying the recorded choice. It cannot reconstruct unrecorded pickups, sales, reroll history or which doors were usable on screen. Forks measure offline coverage only.
