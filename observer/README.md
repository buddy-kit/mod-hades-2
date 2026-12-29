# Optional SteamOS observer

The standalone checkpoint reader needs no loader. This extra experiment uses an existing [Hell2Modding](https://github.com/SGG-Modding/Hell2Modding) profile and ModUtil for live, passive hints. It has been exercised against scripted callbacks. In-game placement, timing, mod conflicts and loader compatibility still need validation. Keep a clean profile for vanilla play.

1. With the game closed, use a separate [r2modman profile](https://sgg-modding.github.io/Hades2ModWiki/docs/installing-mods/steam-deck). Install the dependencies in manifest.json. Local imports may skip dependencies.
2. Import the observer ZIP locally or put main.lua, details.lua and manifest.json under ReturnOfModding/plugins/BuddyKit-HadesBuddy in that profile. Start modded once. Locate the observer folder under ReturnOfModding/plugins_data that contains buddy-offer-v1.txt.
3. Start the native Rust worker with `hades2-buddy --bridge "/path/to/that/folder"` and leave it running during play. To wrap an existing working modded launcher, use `hades2-buddy --bridge "/path/to/that/folder" -- YOUR_EXISTING_COMMAND`. The bridge does not install a loader or change Steam options.
4. Check an ordinary Olympian menu and a fork with two visible rewards. Reroll, close or take a door. The old hint should disappear. The bridge selects a plan only when one supported Aspect matches. Silence is normal for unknown or ambiguous cases.

Visible shop offers use the current world shop objects and their Money prices. Unknown currencies and unaffordable items are skipped. A reroll is considered only on a recognized single-god boon menu with an available button, a known affordable cost, a free core slot among the next two goals and no worthwhile offer. Rerolls are random. Hidden choices, swaps and blocked rows suppress this suggestion.

The adapter also reports available damage totals by source, weapon uses, Armor, Magick, Death Defiances and supported offer multipliers. The profile uses ModUtil for available hit, healing and Magick callbacks. The Bridge reads new complete buddy-frame-v1.txt samples and associates them with matching local checkpoints. Keep the profile directory private. Without a matching save the Bridge can still answer offers. Update the profile and Rust worker together.

The adapter sends IDs, health, current shop prices, reroll costs, replacements, blocked flags and revision to the local worker. It never requests a game action. No network calls. Avoid altered reward rules and speedrun submissions. The last observation and hint remain in the profile directory. To remove the experiment, stop the worker, disable the observer and restore your original launcher if needed.
