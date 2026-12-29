"""Exercise a standalone Bridge launch without a game, Steam, or a player profile."""
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time
import zlib


def word(value):
    return struct.pack("<I", value)


def encode(value):
    if isinstance(value, str):
        data = value.encode()
        return b"S" + word(len(data)) + data
    if isinstance(value, dict):
        pairs = b"".join(encode(k) + encode(v) for k, v in value.items())
        return b"T" + word(0) + word(len(value)) + pairs
    if value is True:
        return b"1"
    return b"N" + struct.pack("<d", value)


def checkpoint():
    run = {
        "RunDepthCache": 2, "GameplayTime": 69,
        "CurrentRoom": {"Name": "F_Combat04"},
        "Hero": {
            "Weapons": {"WeaponTorch": True},
            "Traits": {"1": {"Name": "TorchDetonateAspect"}},
        },
    }
    source = b"\x01" + encode({"GameState": {}, "CurrentRun": run})
    # One literal-only LZ4 block in a synthetic version 18 checkpoint.
    blocks, tail = divmod(len(source) - 15, 255)
    packed = b"\xf0" + b"\xff" * blocks + bytes([tail]) + source
    body = word(18) + bytes(46) + word(len(packed)) + packed
    return b"SGB1" + word(zlib.adler32(body)) + body


def emit(profile):
    frame = profile / "buddy-frame-v1.txt"
    data = Path(os.environ["HADES2_BUDDY_HOME"])
    base = "BUDDY2|1|F_Combat04|2|"
    menu = "70|100/100|1/2||0|170||0||TorchDetonateAspect|c2,WeaponTorch/1500,,,,,140,45,,,90|boon|ApolloWeaponBoon,,,0"
    pick = "71|100/100|1/2||0|170||1|ApolloWeaponBoon|TorchDetonateAspect,ApolloWeaponBoon|none"
    for _ in range(250):
        if (profile / "buddy-reveal-v1.txt").exists():
            break
        time.sleep(0.02)
    assert (profile / "buddy-reveal-v1.txt").read_text() == "0"
    frame.write_text(base + menu + "\n")
    for _ in range(250):
        if any(b'"best":{' in f.read_bytes() for f in data.glob("library/recordings/*.jsonl")):
            break
        time.sleep(0.02)
    else:
        raise AssertionError("no live recommendation")
    # Exit immediately. The Bridge must drain this last observation.
    frame.write_text(base + pick + "\n")


def verify(binary, root):
    profile = root / "test profile"
    profile.mkdir()
    data = root / "data"
    save = profile / "Profile1.sav"
    original = checkpoint()
    save.write_bytes(original)
    env = dict(os.environ, HADES2_BUDDY_HOME=str(data), HADES2_SAVE_DIR=str(profile),
               HADES2_CONTENT=str(root), BUDDY_DATA_DIR=str(root / "platform"))
    subprocess.run([binary, "--bridge", profile, "--", sys.executable,
                    Path(__file__).resolve(), "--emit", profile],
                   cwd=root, env=env, check=True, timeout=20)
    assert save.read_bytes() == original
    archive, = (data / "library/recordings").glob("*.archive")
    first, menu, pick = map(json.loads, archive.read_text().splitlines())
    assert first["outcome"] == "Checkpoint"
    assert menu["combat"]["available_mana"] == 90
    assert menu["live"]["prompt"]["best"]["index"] == 0
    assert pick["live"]["last_pick"] == "ApolloWeaponBoon"
    assert not list(archive.parent.glob("*.jsonl"))
    print("Bridge recorded checkpoint, offer, advice and final pick")


if __name__ == "__main__":
    if sys.argv[1] == "--emit":
        emit(Path(sys.argv[2]))
    else:
        with tempfile.TemporaryDirectory() as tmp:
            verify(Path(sys.argv[1]).resolve(), Path(tmp))
