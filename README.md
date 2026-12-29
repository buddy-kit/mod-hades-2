# Hades II for Buddy

Unofficial test plugin for **Buddy 0.3.0** with the shared networking service. Plan a build and review local nights on macOS and SteamOS. Scoring, stream decoding and checkpoint parsing run locally in Rust. No account or external game SDK is required.

## Combat advice

The overlay weighs your selected build against observed play. An estimate marked **~+** projects a change in total damage if you keep playing the same way. A plain percentage such as **35% Attack** describes a damage share. It does not predict an increase. Conditional effects, swaps and unknown sources can leave a row without an estimate. Protection gains priority when health, Armor or Death Defiances run low.

In **Run History**, the Damage section follows the timeline. It shows cumulative damage, sources, incoming damage and the change since the first sample in the current room. Matched menus preserve the advice shown before the pick. Unmatched choices use a build preview. Older recordings stay unchanged. Choose **Game saves** for counters still present in an existing checkpoint.

Run History opens on **Key** events. Press R3 to cycle **Key**, **Offers**, **Marks** and **All**. Left and right on the D-pad respect that filter. Keyboard arrows and playback still reach every sample. Up and down jump between offers, or rooms in Analysis. Select a room heading or a point on the chart to seek. Back closes Analysis before returning to the latest event.

Use **Analysis** or press the left stick (L3) in a recording to see health and Magick, build goals and room changes up to the cursor. Recorded advice stays intact. The comparison uses the current advisor and a matching selected build. Damage since a pick includes other effects. A likely purchase requires a matching item disappearance and gold delta. A damage source during a Death Defiance interval may include other hits.

Exit directions are relative to the other objects in room coordinates. To see masked rewards when the game exposes them, enable **Settings → Hades II → Reveal Chaos exits** on the gaming device before launch. This is off by default. Revealed information can appear in shared recordings. Shop recommendations combine visible gold prices with build and survival priorities. Check the list again after each purchase.

## Try it

With Buddy 0.3.0 installed, unpack the matching local test archive and run `sh install-test.sh` inside it. Launch Buddy and open **Games → Hades II**. Its optional **Auto-start** checkbox opens the viewer when Buddy detects the game. It does not configure a Steam launch wrapper. If the viewer is already open, use **Games → Hades II → Versions**, select the installed preview and choose **Open**. After upgrading the Buddy application itself, reopen Buddy to load the new host. To remove the preview, quit Buddy and move only the hades2 plugin directory out of its plugins folder. This leaves your game and saves in place.

- **Builds** — Choose one of 24 Aspect plans on the left. Click boons to mark them as held. Try **Glorious Disaster**, select **Prominence Flare** and compare Zeus with a Pom. Now select Heaven Strike. With the two prerequisite groups filled, a Duo becomes possible. Changing plans resets the preview.
- **Run History** — Search **Runs** by Aspect, weapon, date, result or device. Use the star beside the run title to save a favorite on this device. Dates use the local file modification time and may reflect when a recording synced. **Game saves** shows local save history separately. Select **Offers** in the event list to jump between recorded menus. On small screens open **Runs** or expand **Events**. Gold marks a suggestion and green marks the actual pick when known. A **Build preview** uses earlier recorded picks and your current plan when original advice is missing. Select a night and a saved choice to compare the actual pick with advice for a matching Aspect. Use **Plan from night** to load that build into the planner. Compare potential Pom targets or set gold and prices in Shop. Older nights often retain summaries only. Records may show internal names for uncommon traits.
- **Settings** — General has Buddy scale, prereleases, game management and a controller guide. Connections has device grants, pairing and remote build controls. Hades II shows the current checkpoint, icons and save locations. Copy the Steam launch command here on either platform.

Use the bumpers to reach Settings and triggers to cycle sections. D-pad up/down moves between rows, left/right adjusts a value, confirm activates the selected row and back returns to Builds. Each section remembers its row while the plugin is open. Focus the pairing code field and use the controller keyboard to type. With a physical keyboard use Page Up/Page Down, arrows and Enter.

On macOS the Steam wrapper reads game events from a small Lua observer and combines them with matching checkpoints. Only the Bridge records during managed play. The desktop plugin provides planning and playback. The [optional SteamOS observer](observer/README.md) can supply visible choices to the same engine for experimental in-game hints. No game inputs are sent.

## Make your own path

In Builds, narrow the list by weapon, Aspect and god. **Mine** limits it to saved paths. Choose **New build** or **Copy path**, pick the weapon and Aspect, then pick a god. Add up to eight boons in priority order and two Hammers. Choose an item again to remove it. Core slots replace their old occupant. Leave Hammers empty to use the Aspect defaults. Suggestions look at the Aspect and shared goals of the 24 curated paths. They are planning ideas, not a guarantee of eligibility. Save & use selects this path for comparisons and matching overlay decisions on this device. Choose a standard path to stop using it. Use Edit build to change or delete it.

Under **Import or share** paste Buddy JSON or a [BrokenBuilds Boon Synergy Explorer](https://brokenbuilds.gg/hades-ii/tools/boon-synergy-explorer) link. The offline importer reads weapon, Aspect and named god boons. Unrecognized slugs, unsupported Hexes and conflicting core slots produce an error. For a link without an Aspect, first pick one. Copy JSON to share the complete path including Hammers. The executable also accepts `--import 'URL_OR_JSON'` with Buddy closed. Builds live in builds-v1.json under native Hades2 data storage. No site login or download is required.

The controller readers follow [Ravenswatch](https://github.com/buddy-kit/mod-ravenswatch) with optional SDL2 on SteamOS and GameController on Mac. D-pad moves focus, the left stick points, the right stick scrolls and the lower face button selects. The right button backs out. Bumpers switch pages outside the editor. Triggers change paths, nights or gods. In the editor, press L3 to reach the priority list, select a goal, then use the bumpers to reorder it. The top face button moves focus to Save & use. Confirm to save. Choose Fits to hide swaps and existing picks. On Builds, use the top button for a new build and the left button for an on-screen keyboard after selecting a field. Names are generated automatically.

## Watch a run

Use **All Devices** in the header to choose the local profile or a trusted Buddy device. Picking a device opens Run History and leaves sharing permissions unchanged. The selector lists devices even before the first recording arrives. A device marked **Hades II off** needs separate permission for this game. `--peers list` shows the same names and local grants. These labels describe permissions, not online presence.

On both devices open **Manage devices…** or **Settings → Connections**. For a trusted Buddy device choose **Share & follow Hades II** on each side. Otherwise create a code on one, enter it on the other and approve the matching device ID. This shares local Hades II recordings only. Disconnecting stops future access and retains previously received segments. Buddy hosts a separate adapter for each installed game. The shared identity can have one active sync worker at a time. Check local Hades II adapter readiness with `--peers health` and verify a recording arrives separately.

For recording, configure the Bridge on the gaming device. The direct wrapper syntax is `"/absolute/path/to/hades2-buddy" --play -- %command%`. Keep existing launch options intact. The optional observer bridge also records. Use only one launcher. Pick the gaming device in the viewer’s header. The plugin starts on **Run History** and selects the newest live segment or the most recent replay. Up, Down and controller triggers step through recordings. Keyboard arrows step through individual samples. The D-pad steps through filtered events. Page Up and Page Down jump between offers. D-pad Up and Down jump between offers or, in Analysis, rooms. Drag the timeline to scrub, use Space to play or pause and press M to toggle a local bookmark. Home jumps to the first event and End follows the latest event. On a controller use the top face button to mark and Back to close Analysis or follow. Playback waits one to five seconds per event at 1× so paused decisions remain visible. Choose 4× to move faster. Bookmarks stay on this device. Choose a specific segment to stay on it, or **Latest** to follow new segments. Follow latest tracks incoming events and checkpoints. Health and Death Defiance reflect the selected observation. When following a local live recording from an older Bridge, the viewer can fill missing fields from the matching current save without rewriting the recording. Earlier and Later review the recording. Live means an open segment, not a guaranteed connection. Closing the recorder archives a segment. A restarted game may have several segments. Save updates, including Steam Cloud changes, are observations, not frame-by-frame gameplay. Files in the game data directory remain local.

For headless setups use `--peers id`, `--peers share ID` on the source, `--peers follow ID` on the receiver, or `--peers forget ID` to revoke this game only. Verify each device ID independently. `--watch` also records and serves. A different game may own the shared worker until it exits.

### Steam launch options

In **Settings → Hades II** choose **Copy launch command** and paste it into the Steam launch options for Hades II. Keep any existing game arguments. Remove the wrapper before uninstalling the plugin. With Buddy in Applications on macOS, the version-independent command is

```sh
"/Applications/Buddy.app/Contents/MacOS/buddy" --bridge --game hades2 -- %command%
```

The Mac panel follows the focused game window and passes clicks through. Build goals use the equipped Aspect, held traits and saved room reward. Hammer priorities and other targets are conditional. New recorded choices appear briefly after a save, with the most recent pick retained below the goals. The next reward pool and saved exits can be incomplete. While connected, the panel prioritizes open boon, Hammer and Pom menus, gold shop items and exits. Check the highlighted build pick, price, health cost and reroll hint. Hidden rewards, ties, unknown Aspects and single exits can have no recommendation.

For the native Mac Steam executable, Buddy stages a private temporary Content folder with real directories and copy-on-write file clones. If the game and Buddy data folders cannot share clones, Buddy starts the game in checkpoint mode without duplicating the installation. It appends its observer to a private copy of RoomLogic.lua and passes that folder to the game for one launch. Only prefixed game events are decoded from standard output. The observer never sends input or writes saves. The folder is removed on normal exit. Game updates can break this experimental integration. Existing /c= overrides and HADES2_CHECKPOINT_ONLY=1 keep checkpoint mode. The checkpoint overlay waits for a new save. The live overlay stays hidden until gameplay and disappears when events stop or the player returns to the Crossroads. Remove the wrapper to launch normally if startup fails. Restart the game to change the Bridge. Use `--hud-preview` on the Mac plugin executable for an eight-second review of the most recent active-night choice or a labeled example.

### SteamOS display

**Settings → Hades II → Copy launch command** copies the installed executable path and Steam wrapper. Use it with Hades II only. This experimental X11 / Gamescope overlay shows two outstanding build goals from the latest checkpoint. It can lag a pick. Set `HADES2_HEADLESS=1` to record without this display. The wrapper starts the game first and leaves it running if display setup fails.

For exact Olympian choices, Poms, Hammers, priced world shops, rerolls and fork hints, follow the [observer instructions](observer/README.md). Use its bridge launcher instead of stacking wrappers. The Linux package includes these optional profile files. Installation leaves Steam settings, mod managers and game files untouched.

On a confirmed connection, the receiving device can enable **Allow overlay changes** for that peer. Select a saved build and use **Send selected build** in the other device’s Connections. This sets a dedicated overlay override. Use **Use local plan** to clear it. A different Aspect still uses its default path. No remote build library edits are allowed.

## Development

Check out [Buddy 997ff67](https://github.com/buddy-kit/buddy/commit/997ff675316678cd570d837db1bac0751ea9384b) in a sibling folder named `Buddy`. This pins the Buddy 0.3.0 SDK plus the shared device discovery fix from [Buddy #15](https://github.com/buddy-kit/buddy/pull/15). Use stable Rust and Python 3 for packaging.

```sh
cargo test --locked
cargo run --locked -- --inspect
cargo run --locked -- --plans
cargo run --locked -- --advise tests/door.json
python3 scripts/build-plugin.py --target aarch64-apple-darwin --stage /tmp/hades2-test --test-package
```

For SteamOS use `x86_64-unknown-linux-gnu`. Intel Mac is a build target, with no verified binary in this test. The host starts the executable with `--buddy-plugin-ui`. Use `--watch` for headless snapshot monitoring. The plugin and CLI select the newest profile, including Steam Cloud copies, so check the selected profile before reviewing a run.

See [reading checkpoints](docs/telemetry.md), [using the advisor and replay CLI](docs/builds.md) and the [game onboarding checklist](docs/adding-a-game.md).

The planner and Run History resolve icons from your own installed game. Run History uses Keepsake artwork and reward symbols for recorded Max Health and Max Magick changes. The symbols identify the stat, since the recording may omit its source. For a cache-only viewer, update both plugins to alpha.16 or later and refresh the private cache to include this artwork. The Rust reader handles the [720p GUI package](https://sgg-modding.github.io/Hades2ModWiki/docs/creating-mods/texture-packages/custom-pkg-packages) directly, following the [deppth format reference](https://github.com/SGG-Modding/deppth). Run `--check-art` to check detection. For custom locations set `HADES2_CONTENT` to the Content directory. For a personal viewer without the game, run `--cache-art` on your gaming device. Privately copy the printed file to your viewer and run `--import-art /path/to/boons-v1.bin` there. Reopen Hades II in Buddy. The viewer prefers the installed game, then its private user cache, then letter symbols. Keep the cache private and refresh it after game updates. No game script is executed.

### Typography

Buddy uses Caesar Dressing for headings, navigation and settings labels. For body text, values, controls and overlay advice it looks for **P22 Underground SC Heavy** installed by the user. Install a licensed standalone face through Font Book on macOS or Fontconfig on SteamOS and reopen Hades II in Buddy. For nonstandard names, set `HADES2_P22_FONT` to the absolute path of your licensed OTF or TTF when launching Buddy or the SteamOS wrapper. Each device loads its own font. The plugin never extracts the game's compiled fonts or syncs font files.

Missing or unreadable faces fall back to Lato in the plugin and SteamOS HUD. The optional Lua observer uses its host's ImGui font. [P22 licenses](https://p22.com/licensing/) distinguish local use from software embedding. Keep commercial font files out of source control and packages.

Original geometric artwork. [Caesar Dressing](https://github.com/google/fonts/tree/01a583718cbc0ab2e769902225195a95acb9bd50/ofl/caesardressing) and [Lato](https://github.com/google/fonts/tree/main/ofl/lato) are bundled under the SIL Open Font License. No Supergiant artwork or scripts are packaged.
