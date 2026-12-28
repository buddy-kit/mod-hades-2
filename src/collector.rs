use crate::{
    model::{self, Night, Profile},
    paths, save,
};
use anyhow::{Context, Result, ensure};
use std::{fs, io::Write, path::Path, time::Instant};

pub fn load(path: &Path) -> Result<Profile> {
    let p = model::profile(&save::read(path)?);
    Ok(p)
}
pub fn summary(p: &Profile) -> String {
    let screens = p
        .current
        .iter()
        .chain(&p.history)
        .flat_map(|n| &n.screens)
        .collect::<Vec<_>>();
    format!(
        "Revision {} · {} historical runs · {} choice screens · {} confirmed picks",
        p.revision,
        p.history.len(),
        screens.len(),
        screens.iter().filter(|s| s.pick().is_some()).count()
    )
}
pub fn persist(p: &Profile, dir: &Path, slot: u32) -> Result<()> {
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut tmp, p)?;
    tmp.flush()?;
    tmp.persist(dir.join(format!("profile-{slot}.json")))?;
    Ok(())
}
#[derive(Default)]
pub struct Watch {
    last: Option<paths::Source>,
}
impl Watch {
    pub fn poll(&mut self) -> Result<Option<(u32, Profile)>> {
        let dirs = paths::directories();
        let src = paths::newest(&dirs).context("Waiting for a Hades II checkpoint")?;
        if self.last.as_ref() == Some(&src) {
            return Ok(None);
        }
        let p = load(&src.file)?;
        ensure!(
            paths::newest(&dirs).as_ref() == Some(&src),
            "checkpoint changed, retrying"
        );
        self.last = Some(src.clone());
        Ok(Some((src.slot, p)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic_snapshot() {
        let t = tempfile::tempdir().unwrap();
        let p = Profile::default();
        persist(&p, t.path(), 1).unwrap();
        persist(&p, t.path(), 1).unwrap();
        assert_eq!(fs::read_dir(t.path()).unwrap().count(), 1);
        assert_eq!(
            serde_json::from_slice::<Profile>(&fs::read(t.path().join("profile-1.json")).unwrap())
                .unwrap()
                .revision,
            0
        )
    }
}

pub type Feed = std::sync::Arc<std::sync::Mutex<Snapshot>>;
#[derive(Default)]
pub struct Snapshot {
    slot: Option<u32>,
    pub night: Option<Night>,
    pub review: Option<Instant>,
}
impl Snapshot {
    pub fn observe(&mut self, slot: u32, night: Option<Night>) {
        let prior = self.night.as_ref();
        let same =
            self.slot == Some(slot) && prior.map(|n| n.number) == night.as_ref().map(|n| n.number);
        if !same {
            self.review = None;
        }
        if let Some(n) = &night
            && n.outcome == "Checkpoint"
            && let Some(s) = n.screens.last()
            && s.pick().is_some()
            && same
            && prior.is_some_and(|p| {
                n.screens.len() > p.screens.len() && n.screens.starts_with(&p.screens)
            })
        {
            self.review = Some(Instant::now());
        } else if prior.and_then(|n| n.screens.last())
            != night.as_ref().and_then(|n| n.screens.last())
        {
            self.review = None;
        }
        self.slot = Some(slot);
        self.night = night.filter(|n| n.outcome == "Checkpoint");
    }
}
#[test]
fn review_requires_fresh_pick_on_same_night() {
    use crate::model::{Offer, Screen};
    let mut snap = Snapshot::default();
    let mut n = Night {
        number: 8,
        outcome: "Checkpoint".into(),
        ..Default::default()
    };
    let s = Screen {
        room: Some(1),
        giver: "ZeusUpgrade".into(),
        options: vec![Offer {
            chosen: Some(true),
            ..Offer::new("ZeusWeaponBoon")
        }],
    };
    n.screens.push(s.clone());
    snap.observe(1, Some(n.clone()));
    assert!(snap.review.is_none());
    n.screens.push(s);
    snap.observe(1, Some(n.clone()));
    assert!(snap.review.is_some());
    snap.observe(2, Some(n.clone()));
    assert!(snap.review.is_none());
    n.outcome = "Defeat".into();
    snap.observe(2, Some(n));
    assert!(snap.night.is_none());
}
