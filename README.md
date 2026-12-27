# Hades II for Buddy

Unofficial test plugin for **Buddy 0.2.0**. Plan a build and review local nights on macOS and SteamOS. All scoring and checkpoint decoding run locally in Rust. No account, external game SDK or game modification is required.

## Try it

With Buddy 0.2.0 installed, unpack the matching local test archive and run `sh install-test.sh` inside it. Launch Buddy and open **Games → Hades II**. If Buddy was already open, restart it first. To remove the preview, quit Buddy and move only the hades2 plugin directory out of its plugins folder. This leaves your game and saves in place.

- **Builds** — Choose one of 24 Aspect plans on the left. Click boons to mark them as held. Try **Glorious Disaster**, select **Prominence Flare** and compare Zeus with a Pom. Now select Heaven Strike. With the two prerequisite groups filled, a Duo becomes possible. Changing plans resets the preview.
- **Chronicle** — Browse the newest local profile. Select a night and a saved choice to compare the actual pick with advice for a matching Aspect. Use **Plan from night** to load that build into the planner. Compare potential Pom targets or set gold and prices in Shop. Older nights often retain summaries only. Records may show internal names for uncommon traits.
- **Settings** — See checkpoint discovery, profile status and Buddy display preferences. Use Tab and Up/Down to browse, and a pointer or touchscreen for controls.

The game can run on the same Mac or SteamOS machine. Checkpoints refresh while the plugin is open. They do not prove which menu or exits are currently visible. The planner supports manual door comparisons. The [optional SteamOS observer](observer/README.md) can supply visible choices to the same engine for experimental in-game hints. No game inputs are sent.

## Watch a run

On both devices open Settings → Connections. For a trusted Buddy device choose **Share & follow Hades II** on each side. Otherwise create a code on one, enter it on the other and approve the matching device ID. This shares local Hades II recordings only. Disconnecting stops future access and retains previously received segments. Buddy 0.2.0 allows one active game sync worker per identity. Close a running Ravenswatch viewer or recorder before expecting Hades II sync.

Open the plugin on the gaming device or use the installed executable as a launch wrapper, `"/absolute/path/to/hades2-buddy" --play -- %command%`. Keep existing launch options intact. The optional observer bridge also records. Use only one launcher. In **Chronicle** on the viewer open the source selector and pick the device marked Live. Follow latest tracks newly saved checkpoints. Earlier and Later review the recording. Live means an open segment, not a guaranteed connection. Closing the recorder archives a segment. A restarted game may have several segments. Save updates, including Steam Cloud changes, are observations, not frame-by-frame gameplay. Files in the game data directory remain local.

For headless setups use `--peers id`, `--peers share ID` on the source, `--peers follow ID` on the receiver, or `--peers forget ID` to revoke this game only. Verify each device ID independently. `--watch` also records and serves. A different game may own the shared worker until it exits.

## Experimental Mac overlay

On macOS 14 or newer, select a plan in Builds, mark any held boons, then use **Settings → Start overlay**. The first manual start asks macOS for Screen Recording access. If macOS requires a restart, reopen Buddy after granting access. Use **Stop overlay** to end capture.

The helper looks only for the foreground native Hades II window. It passes local text observations to Rust and keeps no images. It requires an English boon or Hammer heading and at least two recognized titles on consecutive observations. It uses the loadout at startup. Restart it after editing the plan. This preview can miss text and cannot reliably detect disabled choices. It does not read door icons. The offline fixture exercises Vision without capturing a screen.

## Development

Check out [Buddy v0.2.0](https://github.com/buddy-kit/buddy/releases/tag/v0.2.0) in a sibling folder named `Buddy`. Use stable Rust and Python 3 for packaging.

```sh
cargo test --locked
cargo run --locked -- --inspect
cargo run --locked -- --plans
cargo run --locked -- --advise tests/door.json
python3 scripts/build-plugin.py --target aarch64-apple-darwin --stage /tmp/hades2-test --test-package
```

For SteamOS use `x86_64-unknown-linux-gnu`. Intel Mac is a build target, with no verified binary in this test. The host starts the executable with `--buddy-plugin-ui`. Use `--watch` for headless snapshot monitoring. The plugin and CLI select the newest profile, including Steam Cloud copies, so check the selected profile before reviewing a run.

Read the [telemetry notes](docs/telemetry.md), [advisor and validation notes](docs/builds.md), [initial investigation](docs/hades-ii.md) and [game onboarding checklist](docs/adding-a-game.md).

The planner and Chronicle resolve icons from your own installed game. The Rust reader handles the [720p GUI package](https://sgg-modding.github.io/Hades2ModWiki/docs/creating-mods/texture-packages/custom-pkg-packages) directly, following the [deppth format reference](https://github.com/SGG-Modding/deppth). Run `--check-art` to check detection. For custom locations set `HADES2_CONTENT` to the Content directory. Missing or unsupported packs fall back to letter symbols. No game script is executed.

Original geometric artwork. [Spectral SC](https://github.com/google/fonts/tree/main/ofl/spectralsc) and [Lato](https://github.com/google/fonts/tree/main/ofl/lato) are bundled under the SIL Open Font License. No Supergiant artwork or scripts are packaged.
