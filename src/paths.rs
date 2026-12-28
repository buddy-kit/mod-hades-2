use anyhow::{Context, Result};
use directories::{BaseDirs, ProjectDirs};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn data() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("HADES2_BUDDY_HOME") {
        return Ok(p.into());
    }
    Ok(ProjectDirs::from("io", "Buddy", "Hades2")
        .context("missing user data directory")?
        .data_local_dir()
        .into())
}
pub fn reveal_chaos() -> bool {
    data().is_ok_and(|base| std::fs::read(base.join("reveal-chaos")).as_deref().ok() == Some(b"1"))
}
pub fn set_reveal(on: bool) -> Result<()> {
    let dir = data()?;
    std::fs::create_dir_all(&dir)?;
    let tmp = tempfile::NamedTempFile::new_in(&dir)?;
    std::io::Write::write_all(&mut tmp.as_file(), if on { b"1" } else { b"0" })?;
    tmp.persist(dir.join("reveal-chaos"))?;
    Ok(())
}
pub fn art_cache() -> Result<PathBuf> {
    let dir = match std::env::var_os("HADES2_BUDDY_HOME") {
        Some(p) => PathBuf::from(p).join("cache"),
        None => ProjectDirs::from("io", "Buddy", "Hades2")
            .context("missing user cache directory")?
            .cache_dir()
            .to_owned(),
    };
    Ok(dir.join("boons-v1.bin"))
}
fn libraries(steam: &Path) -> Vec<PathBuf> {
    let mut libs = vec![steam.to_owned()];
    if let Ok(vdf) = std::fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
        for line in vdf.lines() {
            let mut p = line.split('"').skip(1).step_by(2);
            if p.next() == Some("path")
                && let Some(s) = p.next()
                && Path::new(s).is_absolute()
            {
                libs.push(s.into())
            }
        }
    }
    libs
}
pub fn content() -> Option<PathBuf> {
    if let Some(v) = std::env::var_os("HADES2_CONTENT") {
        return Some(v.into());
    }
    let base = BaseDirs::new()?;
    let home = base.home_dir();
    [
        base.data_dir().join("Steam"),
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ]
    .iter()
    .flat_map(|p| libraries(p))
    .flat_map(|p| {
        let game = p.join("steamapps/common/Hades II");
        [
            game.join("Content"),
            game.join("Hades II.app/Contents/Resources/Content"),
        ]
    })
    .find(|p| p.join("Packages/720p/GUI.pkg").is_file())
}
pub fn directories() -> Vec<PathBuf> {
    if let Some(p) = std::env::var_os("HADES2_SAVE_DIR") {
        return vec![p.into()];
    }
    let Some(base) = BaseDirs::new() else {
        return vec![];
    };
    if cfg!(target_os = "macos") {
        return vec![base.data_dir().join("Supergiant Games/Hades II")];
    }
    let home = base.home_dir();
    let mut dirs = Vec::new();
    for steam in [
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        base.data_dir().join("Steam"),
    ] {
        for dir in libraries(&steam) {
            let p = dir.join(
                "steamapps/compatdata/1145350/pfx/drive_c/users/steamuser/Saved Games/Hades II",
            );
            if let Ok(p) = p.canonicalize()
                && !dirs.contains(&p)
            {
                dirs.push(p)
            }
        }
    }
    dirs
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub file: PathBuf,
    pub time: SystemTime,
    pub len: u64,
    pub slot: u32,
}
fn source(file: PathBuf) -> Option<Source> {
    let name = file
        .file_name()?
        .to_str()?
        .strip_prefix("Profile")?
        .strip_suffix(".sav")?;
    let slot = name.strip_suffix("_Temp").unwrap_or(name).parse().ok()?;
    let m = file.metadata().ok()?;
    (m.is_file() && m.len() > 0).then_some(Source {
        time: m.modified().ok()?,
        len: m.len(),
        file,
        slot,
    })
}
pub fn newest(dirs: &[PathBuf]) -> Option<Source> {
    dirs.iter()
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .flatten()
        .flatten()
        .filter_map(|e| source(e.path()))
        .max_by_key(|s| (s.time, s.file.clone()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovers_separate_library_and_only_checkpoints() {
        let t = tempfile::tempdir().unwrap();
        let steam = t.path();
        std::fs::create_dir(steam.join("steamapps")).unwrap();
        std::fs::write(
            steam.join("steamapps/libraryfolders.vdf"),
            r#" "path"  "/run/media/a b" "#,
        )
        .unwrap();
        assert!(libraries(steam).contains(&PathBuf::from("/run/media/a b")));
        let dirs = [steam.to_owned()];
        for name in ["Profile1.v.sav", "Profile2.sav.bak", "Profile1_Temp.sav"] {
            std::fs::write(steam.join(name), "a").unwrap()
        }
        assert_eq!(newest(&dirs).unwrap().slot, 1)
    }
}
