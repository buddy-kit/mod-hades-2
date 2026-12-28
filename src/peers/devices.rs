use super::Replica;
use std::collections::BTreeMap;

pub struct Device {
    pub id: String,
    pub label: String,
    pub following: bool,
    pub sharing: bool,
    pub trusted: bool,
}

impl Device {
    pub fn status(&self) -> &'static str {
        match (self.following, self.sharing) {
            (true, true) => "Share & follow",
            (true, false) => "Following",
            (false, true) => "Sharing only",
            _ => "Hades II off",
        }
    }
}

pub fn list(p: &Replica, local: &str) -> anyhow::Result<Vec<Device>> {
    let trusted = p.trusted_devices()?;
    let following = p.followed();
    let sharing = p.readers();
    let mut ids = trusted.clone();
    ids.extend(following.iter().cloned());
    ids.extend(sharing.iter().cloned());
    let mut counts = BTreeMap::new();
    for label in [local, "All Devices", "Manage devices…", "This device"] {
        counts.insert(label.to_lowercase(), 1);
    }
    let mut devices: Vec<_> = ids
        .into_iter()
        .map(|id| {
            let label = p.device_name(&id).unwrap_or_else(|| id[..10].into());
            *counts.entry(label.to_lowercase()).or_default() += 1;
            Device {
                trusted: trusted.contains(&id),
                following: following.contains(&id),
                sharing: sharing.contains(&id),
                label,
                id,
            }
        })
        .collect();
    devices.sort_by_key(|d| d.label.to_lowercase());
    for d in &mut devices {
        if counts[&d.label.to_lowercase()] > 1 {
            d.label = format!("{} · {}", &d.id[..8], d.label);
        }
    }
    Ok(devices)
}

#[test]
fn shared_names_and_separate_access() -> anyhow::Result<()> {
    use crate::recordings;
    use buddy_net::replica::{Access, DeviceStore};
    use std::fs;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let store = DeviceStore::at(root.join("devices"));
    let game = |protocol| {
        let mut library = recordings::library(root);
        library.protocol = protocol;
        Replica::new(root.join("legacy"), library).with_devices(store.clone())
    };
    let other = game(b"other")?;
    let h = game(b"hades")?;
    let id = iroh::SecretKey::generate().public().to_string();
    fs::create_dir_all(root.join("devices/trusted"))?;
    fs::create_dir_all(root.join("devices/names"))?;
    fs::write(root.join("devices/trusted").join(&id), b"")?;
    fs::write(root.join("devices/names").join(&id), "Deck")?;
    other.enable_trusted(&id)?;
    let rows = list(&h, "Mac")?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].label, "Deck");
    assert_eq!(rows[0].status(), "Hades II off");
    assert!(!h.configured());
    h.enable_trusted(&id)?;
    assert!(list(&h, "deck")?[0].label.starts_with(&id[..8]));
    assert!(list(&h, "Mac")?[0].following);
    h.set(&id, Access::Forget)?;
    assert!(other.paired().contains(&id));
    assert!(!h.configured());
    assert_eq!(list(&h, "Mac")?.len(), 1);
    Ok(())
}

#[test]
fn confirmed_pair_in_another_game_appears_without_recording_access() -> anyhow::Result<()> {
    use buddy_net::replica::{Access, DeviceStore};
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    let store = DeviceStore::at(root.join("devices"));
    let mut lib = crate::recordings::library(root);
    lib.protocol = b"other-game";
    let other = Replica::new(root.join("other"), lib).with_devices(store.clone())?;
    let h =
        Replica::new(root.join("hades"), crate::recordings::library(root)).with_devices(store)?;
    let id = iroh::SecretKey::generate().public().to_string();
    other.set(&id, Access::Pair)?;
    assert!(list(&h, "Mac")?.is_empty());
    let games = root.join("devices/games");
    let pair = std::fs::read_dir(games)?
        .flatten()
        .map(|dir| dir.path().join("pair").join(&id))
        .find(|f| f.is_file())
        .unwrap();
    std::fs::write(pair, b"1")?;
    let names = root.join("devices/names");
    std::fs::create_dir_all(&names)?;
    std::fs::write(names.join(&id), "Deck")?;
    let rows = list(&h, "Mac")?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].label, "Deck");
    assert_eq!(rows[0].status(), "Hades II off");
    assert!(rows[0].trusted && !h.configured());
    other.forget_device(&id)?;
    assert!(list(&h, "Mac")?.is_empty());
    Ok(())
}
