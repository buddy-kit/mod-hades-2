# Build decisions

Run `hades2-buddy --plans` to see the 24 presets. Each is a strategy for one Aspect. Select it deliberately for a hypothetical build. Recordings must match the Aspect for automatic advice. The first two groups of each Duo plan are alternative prerequisite sets. The remaining groups are supporting picks. Owning the prerequisites never guarantees an offer.

Strategy references include [Lee Reamsnyder's aspect guide](https://www.leereamsnyder.com/hades-2-build-guide), the [Staff starter](https://mobalytics.gg/hades-2/builds/witchs-staff-starter-build), [Thanatos](https://mobalytics.gg/hades-2/builds/thanatos-axe-max-damage) and [Black Coat](https://mobalytics.gg/hades-2/builds/black-coat-starter-build). Check [Glorious Disaster](https://hades.wiki.gg/wiki/Hades_2%3AGlorious_Disaster) and [Scalding Vapor](https://hades.wiki.gg/wiki/Hades_2%3AScalding_Vapor) prerequisites in the current Codex after patches. Priorities are handwritten heuristics.

Additional Aspect references include [Anubis](https://mobalytics.gg/hades-2/builds/aspect-of-anubis-staff), [Artemis](https://mobalytics.gg/hades-2/builds/parry-x-aphrodite-artemis), [the Morrigan](https://mobalytics.gg/hades-2/builds/aspect-of-the-morrigan), [Supay](https://mobalytics.gg/hades-2/builds/soup-ay-recipe), [Nergal](https://mobalytics.gg/hades-2/builds/undefeatable-nergal-build), [Hel](https://mobalytics.gg/hades-2/builds/unleash-hel-skulls), [Selene](https://hadesbuilds.com/en/hades2/coat/sky-fall-selene/) and [Shiva](https://mobalytics.gg/hades-2/builds/shiva-one-punch-destruction).

## Run an experiment

```sh
hades2-buddy --advise tests/door.json
hades2-buddy --replay /path/to/fixtures/*.run-record.json
```

The first command also accepts JSON on stdin. Set kind to boon, hammer, door, pom or shop. Use visible IDs only. Supply held IDs, any known replacement in replaces, blocked flags and optionally rarity. Health is [current, maximum]. Shops require gold and a prices array in offer order. The result includes a zero-based index and reason. Null means abstain. A player can prefer survival, farming or another strategy. No gameplay input is sent.

The second command reads [Run Planner v1 fixtures](https://github.com/maybe-adamant/RunPlanner/tree/4e5b69ef220a3f664899290e532a85d67254d491/packages/run-import/test/run-record/fixtures). It scores each screen before applying the recorded choice. It cannot reconstruct unrecorded pickups, sales, reroll history or which doors were usable on screen. Forks measure offline coverage only.

On the 17 reference records, 15 matched a preset. The other two had a dummy weapon identifier. Of 342 menus with 1,002 options, 327 matched an Aspect and 86 received a suggestion. The recorded choice agreed 36 times. Of 267 multi-door records in matched runs, 105 received a suggestion. These small, overlapping fixtures test parsing and coverage. Agreement with a player pursuing a different build cannot establish win rate.
