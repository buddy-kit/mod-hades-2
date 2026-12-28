# Reading checkpoints

The Rust reader watches the main and temporary Hades II checkpoints. It reads no process memory and executes no game code. The optional [SteamOS observer](../observer/README.md) can provide pending choices separately.

The reader checks SGB1, the Adler checksum, header version, LZ4 bounds and Lua table budgets. Unsupported versions fail closed. Only explicit choice flags count. Rerolls, button positions, hidden options and reasons for a run ending cannot be recovered reliably from these files. The current record may describe a finished night. Its number is a local estimate after the highest history index.

The CLI chooses the newest ProfileN.sav or ProfileN_Temp.sav by modification time. Set HADES2_SAVE_DIR to restrict discovery to a custom directory. Use --inspect FILE for a specific profile. --export emits normalized JSON on stdout. --watch writes a replacement profile snapshot in the plugin data directory when the checkpoint changes. Set HADES2_BUDDY_HOME to isolate that directory. Snapshots can contain personal play history. The recorder writes normalized active-night checkpoints to private JSONL segments. Buddy can exchange these segments and their completed archives only with explicitly authorized devices. The full profile and peer cache are excluded. Use the Bridge wrapper or `--watch` to record. Buddy manages the network adapter separately.
