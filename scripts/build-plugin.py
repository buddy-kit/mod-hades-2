#!/usr/bin/env python3
"""Stage a Buddy plugin, optionally with a local test manifest."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def notices(target, dest):
    meta = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--filter-platform", target], cwd=ROOT))
    texts = {}
    for package in meta["packages"]:
        if not package["source"]:
            continue
        root = Path(package["manifest_path"]).parent
        name = package["name"]
        files = [p for p in root.iterdir() if p.is_file() and
                 p.name.lower().startswith(("license", "copying", "notice", "licence"))]
        if name == "bcdec_rs":
            files.append(ROOT / "licenses" / "bcdec_rs.txt")
        if name == "epaint_default_fonts":
            files.extend((root / "fonts").glob("*.txt"))
        for project in ("egui", "profiling", "objc2"):
            if ("/" + project in (package["repository"] or "") or project == "objc2" and name in ("dispatch", "dispatch2")) and (
                    not files or name == "epaint_default_fonts"):
                files.append(ROOT / "licenses" / (project + ".txt"))
        if not files and package["license"] in ("MIT OR Apache-2.0", "Apache-2.0 OR MIT"):
            files.append(ROOT / "licenses" / "Apache-2.0.txt")
        if not files:
            raise SystemExit("Missing license for " + name)
        for f in sorted(files):
            texts.setdefault(f.read_text(encoding="utf-8").strip(), []).append(
                f"{name} {package['version']} ({package['license']})")
    with dest.open("w", encoding="utf-8") as out:
        for text, labels in texts.items():
            print(", ".join(labels), text, "", sep="\n", file=out)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", required=True)
    parser.add_argument("--stage", type=Path, required=True)
    parser.add_argument("--test-package", action="store_true")
    args = parser.parse_args()
    meta = json.loads((ROOT / "plugin.json").read_text())
    target = args.target
    executable = meta["entrypoints"][target]
    dest = args.stage.resolve()
    dest.mkdir(parents=True, exist_ok=True)
    if any(dest.iterdir()):
        raise SystemExit("Use an empty stage directory to avoid shipping stale files")
    output = ROOT / os.environ.get("CARGO_TARGET_DIR", "target")
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", target],
                   check=True, cwd=ROOT)
    shutil.copy2(output / target / "release" / executable, dest / executable)
    (dest / executable).chmod(0o755)
    icon = "assets/buddy-icon-macos.png" if target.endswith("-apple-darwin") else "buddy-icon.png"
    shutil.copy2(ROOT / icon, dest / "buddy-icon.png")
    for name in ("README.md", "CHANGELOG.md", "buddy-window.json", "buddy-theme.css"):
        shutil.copy2(ROOT / name, dest)
    shutil.copy2(ROOT / "assets/caesar-dressing/CaesarDressing-Regular.ttf", dest / "buddy-heading.ttf")
    licenses = dest / "licenses"
    licenses.mkdir(exist_ok=True)
    for font in ("lato", "caesar-dressing"):
        shutil.copy2(ROOT / "assets" / font / "OFL.txt", licenses / (font + "-OFL.txt"))
    notices(target, licenses / "ThirdPartyNotices.txt")
    if target.endswith("-linux-gnu"):
        shutil.copytree(ROOT / "observer", dest / "observer", dirs_exist_ok=True,
                        ignore=shutil.ignore_patterns("native.lua"))
        entry = dest / "observer/main.lua"
        helper = dest / "observer/details.lua"
        loader = 'dofile((_PLUGIN.plugins_mod_folder_path or "observer") .. "/details.lua")'
        assert loader in entry.read_text()
        entry.write_text(entry.read_text().replace(loader, "(function()\n" + helper.read_text() + "\nend)()"))
    if args.test_package:
        shutil.copy2(ROOT / "scripts/install-test.sh", dest)
        manifest = {k: meta[k] for k in ("id", "name", "api", "version", "description", "author", "homepage", "game_processes")}
        manifest.update(target=target, entrypoint=executable)
        (dest / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")


if __name__ == "__main__":
    main()
