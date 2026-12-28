//! Private per-launch Mac content tree. Steam's bundle remains read-only.
use crate::{live, paths};
use anyhow::{Context, Result, ensure};
use std::{
    ffi::{CString, OsString},
    fs,
    io::{BufReader, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::SyncSender,
    thread,
};

pub fn spawn(
    path: &Path,
    args: &[OsString],
    tx: SyncSender<live::Update>,
) -> Result<(Child, Option<tempfile::TempDir>)> {
    let mut cmd = Command::new(path);
    cmd.args(args);
    let mut session = None;
    if path.ends_with("Hades II.app/Contents/MacOS/Hades II")
        && std::env::var_os("HADES2_CHECKPOINT_ONLY").is_none()
        && !args.iter().any(|a| {
            let a = a.to_string_lossy().to_ascii_lowercase();
            matches!(a.as_str(), "/c" | "-c") || a.starts_with("/c=") || a.starts_with("-c=")
        })
    {
        match prepare(path) {
            Ok((dir, option)) => {
                cmd.arg(option).stdout(Stdio::piped());
                session = Some(dir);
            }
            Err(e) => eprintln!("Using checkpoint mode: {e:#}"),
        }
    }
    let mut child = cmd.spawn()?;
    if let Some(pipe) = child.stdout.take() {
        thread::spawn(move || {
            let mut first = true;
            live::drain(BufReader::new(pipe), |update| {
                if first && matches!(update, live::Update::Frame(_)) {
                    eprintln!("Hades II Buddy · Game events connected");
                    first = false;
                }
                let _ = tx.try_send(update);
            });
        });
    }
    Ok((child, session))
}

fn prepare(exe: &Path) -> Result<(tempfile::TempDir, OsString)> {
    let exe = exe.canonicalize()?;
    let content = exe
        .ancestors()
        .nth(2)
        .context("missing bundle")?
        .join("Resources/Content");
    let base = paths::data()?;
    fs::create_dir_all(&base)?;
    let dir = stage(&content, &base)?;
    let cwd = std::env::current_dir()?.canonicalize()?;
    let mut option = OsString::from("/c=");
    option.push(relative(&cwd, &dir.path().canonicalize()?));
    Ok((dir, option))
}

fn relative(from: &Path, to: &Path) -> PathBuf {
    let common = from
        .components()
        .zip(to.components())
        .take_while(|(a, b)| a == b)
        .count();
    let mut path: PathBuf = from.components().skip(common).map(|_| "..").collect();
    path.extend(to.components().skip(common));
    path
}

// Cocoa directory enumeration skips linked roots. Clone regular files only so
// unsupported volumes fail back to the original game without a full copy.
fn clone_resources(content: &Path, dest: &Path, sub: &Path) -> Result<()> {
    fs::create_dir(dest.join(sub))?;
    for entry in fs::read_dir(content.join(sub))? {
        let entry = entry?;
        let relative = sub.join(entry.file_name());
        if relative == Path::new("Scripts/RoomLogic.lua") {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            clone_resources(content, dest, &relative)?;
        } else {
            ensure!(
                kind.is_file(),
                "unsupported content entry {}",
                relative.display()
            );
            let from = CString::new(entry.path().as_os_str().as_bytes())?;
            let to = CString::new(dest.join(&relative).as_os_str().as_bytes())?;
            // SAFETY: Both NUL-terminated paths live through this synchronous call.
            if unsafe { libc::clonefile(from.as_ptr(), to.as_ptr(), 0) } != 0 {
                return Err(std::io::Error::last_os_error())
                    .with_context(|| format!("cloning {}", relative.display()));
            }
        }
    }
    Ok(())
}

fn stage(content: &Path, base: &Path) -> Result<tempfile::TempDir> {
    let src = content.join("Scripts/RoomLogic.lua");
    ensure!(src.metadata()?.len() < 2_000_000, "unexpected script size");
    let text = fs::read_to_string(src)?;
    ensure!(
        text.contains("function StartRoom(")
            && text.contains("function AssignRoomToExitDoor(")
            && !text.contains("BUDDY2|"),
        "unsupported room script"
    );
    let dir = tempfile::Builder::new()
        .prefix("launch-")
        .tempdir_in(base)?;
    let dest = dir.path().join("Content");
    ensure!(
        !dir.path()
            .canonicalize()?
            .starts_with(content.canonicalize()?),
        "launch directory inside game content"
    );
    clone_resources(content, &dest, Path::new(""))?;
    let mut file = fs::File::create_new(dest.join("Scripts/RoomLogic.lua"))?;
    file.write_all(text.as_bytes())?;
    let observer = include_str!("../observer/native.lua").replace(
        "dofile(\"observer/details.lua\")",
        &format!(
            "(function()\n{}\nend)()",
            include_str!("../observer/details.lua")
        ),
    );
    let observer = if paths::reveal_chaos() {
        observer.replace("local revealChaos = false", "local revealChaos = true")
    } else {
        observer
    };
    writeln!(file, "\n{observer}")?;
    Ok(dir)
}

#[test]
fn isolated_copy_is_removed_without_touching_game() -> Result<()> {
    let root = tempfile::tempdir()?;
    let dir = root.path().join("game/Content");
    let scripts = dir.join("Scripts");
    fs::create_dir_all(&scripts)?;
    fs::create_dir(dir.join("Maps"))?;
    fs::write(dir.join("Maps/Hub_Main.map"), "map")?;
    let original = "function StartRoom() end\nfunction AssignRoomToExitDoor() end";
    let path = scripts.join("RoomLogic.lua");
    fs::write(&path, original)?;
    fs::write(scripts.join("Main.lua"), "main")?;
    let session = stage(&dir, root.path())?;
    let tmp = session.path().to_owned();
    assert!(fs::read_to_string(tmp.join("Content/Scripts/RoomLogic.lua"))?.contains("BUDDY2|"));
    let maps = tmp.join("Content/Maps");
    assert!(maps.is_dir() && !maps.is_symlink());
    let map = maps.join("Hub_Main.map");
    assert_eq!(fs::read_to_string(&map)?, "map");
    assert!(!map.is_symlink());
    fs::write(map, "private")?;
    assert_eq!(fs::read_to_string(dir.join("Maps/Hub_Main.map"))?, "map");
    assert_eq!(
        scripts.join(relative(&scripts, &tmp)).canonicalize()?,
        tmp.canonicalize()?
    );
    drop(session);
    assert!(!tmp.exists());
    assert_eq!(fs::read_to_string(path)?, original);
    Ok(())
}
