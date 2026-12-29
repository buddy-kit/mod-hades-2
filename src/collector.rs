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
    pub fn predates(&self, start: std::time::SystemTime) -> bool {
        self.last.as_ref().is_some_and(|s| s.time < start)
    }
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
    pub stream: Option<(Instant, Night)>,
    waiting: std::collections::VecDeque<(Instant, u32, Night)>,
    window: crate::combat::Window,
    pub checkpoint_active: bool,
}
impl Snapshot {
    pub fn checkpoint(&self) -> Option<&Night> {
        self.night.as_ref().filter(|_| self.checkpoint_active)
    }
    #[cfg(target_os = "macos")]
    pub fn hud(&self, native: bool) -> Option<&Night> {
        if !native {
            return self.checkpoint();
        }
        self.stream
            .as_ref()
            .filter(|(t, _)| t.elapsed() < std::time::Duration::from_secs(2))
            .map(|(_, n)| n)
    }
    pub fn observe(&mut self, slot: u32, night: Option<Night>, active: bool) {
        self.checkpoint_active = active;
        let prior = self.night.as_ref();
        let same = self.slot == Some(slot)
            && prior.map(|n| n.number) == night.as_ref().map(|n| n.number)
            && !prior
                .zip(night.as_ref())
                .is_some_and(|(a, b)| crate::recordings::rolled_back(a, b));
        if !same {
            self.waiting.clear();
            if self.slot != Some(0) {
                self.stream = None;
                self.window = Default::default();
            }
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
    snap.observe(1, Some(n.clone()), true);
    assert!(snap.review.is_none());
    n.screens.push(s);
    snap.observe(1, Some(n.clone()), true);
    assert!(snap.review.is_some());
    snap.observe(2, Some(n.clone()), true);
    assert!(snap.review.is_none());
    n.outcome = "Defeat".into();
    snap.observe(2, Some(n), true);
    assert!(snap.night.is_none());
}
fn attach(n: &mut Night, base: &Night) -> bool {
    if base.number != n.number
        || base.depth != n.depth
        || base.outcome != "Checkpoint"
        || (!n.aspect.is_empty() && !base.aspect.is_empty() && n.aspect != base.aspect)
        || (!n.weapon.is_empty() && !base.weapon.is_empty() && n.weapon != base.weapon)
        || n.seconds
            .zip(base.seconds)
            .is_some_and(|(t, s)| t.saturating_add(1) < s)
        || n.live.as_ref().is_none_or(|s| {
            (!base.room_id.is_empty() && base.room_id != s.room)
                || (s.picks as usize) < base.screens.len()
                || (s.picks as usize == base.screens.len()
                    && !s.last_pick.is_empty()
                    && base
                        .screens
                        .last()
                        .and_then(crate::model::Screen::pick)
                        .is_some_and(|p| p.id != s.last_pick))
        })
    {
        return false;
    }
    n.revision = base.revision;
    n.room_id.clone_from(&base.room_id);
    n.screens.clone_from(&base.screens);
    n.route.clone_from(&base.route);
    n.fear = base.fear;
    if n.weapon.is_empty() {
        n.weapon.clone_from(&base.weapon);
    }
    if n.aspect.is_empty() {
        n.aspect.clone_from(&base.aspect);
    }
    true
}

// Offers can arrive between the room transition and the next save poll.
pub fn reconcile(feed: &Feed, recorder: Option<&mut crate::recordings::Recorder>) {
    let mut snap = feed.lock().unwrap();
    let mut waiting = std::mem::take(&mut snap.waiting);
    let Some(rec) = recorder else { return };
    let Some(base) = snap.night.as_ref() else {
        return;
    };
    let (slot, base) = (snap.slot, base.clone());
    while let Some((at, s, mut n)) = waiting.pop_front() {
        if at.elapsed() > std::time::Duration::from_secs(3)
            || slot != Some(s)
            || n.number != base.number
        {
            continue;
        }
        if attach(&mut n, &base) {
            drop(snap);
            if let Err(e) = rec.event(s, &n) {
                eprintln!("Recording delayed event: {e}");
            }
            snap = feed.lock().unwrap();
        } else if n.depth > base.depth {
            snap.waiting.push_back((at, s, n));
        }
    }
}

pub fn receive(
    feed: &Feed,
    recorder: Option<&mut crate::recordings::Recorder>,
    update: crate::live::Update,
) {
    let now = Instant::now();
    let mut snap = feed.lock().unwrap();
    let crate::live::Update::Frame(mut n) = update else {
        snap.window = Default::default();
        snap.waiting.clear();
        snap.stream = None;
        return;
    };
    let slot = snap
        .slot
        .filter(|_| snap.night.as_ref().is_some_and(|b| attach(&mut n, b)));
    let recent = n
        .combat
        .as_ref()
        .and_then(|c| snap.window.recent(n.number, n.depth?, n.seconds?, c));
    if let Some(p) = n.live.as_mut().and_then(|s| s.prompt.as_mut()) {
        p.evaluate(
            crate::peers::overlay().as_ref(),
            n.defiance,
            n.combat.as_ref(),
            recent.as_ref(),
        );
    }
    if slot.is_none()
        && recorder.is_some()
        && let (Some(s), Some(base)) = (snap.slot, &snap.night)
        && s != 0
        && base.number == n.number
        && base.depth.and_then(|d| d.checked_add(1)) == n.depth
        && n.live
            .as_ref()
            .is_some_and(|l| l.prompt.is_some() || !l.last_pick.is_empty())
        && snap
            .waiting
            .back()
            .is_none_or(|(_, _, old)| old.live != n.live || old.depth != n.depth)
    {
        if snap.waiting.len() >= 16 {
            snap.waiting.pop_front();
        }
        snap.waiting.push_back((now, s, (*n).clone()));
    }
    snap.stream = Some((now, (*n).clone()));
    drop(snap);
    if let (Some(rec), Some(slot)) = (recorder, slot)
        && let Err(e) = rec.event(slot, &n)
    {
        eprintln!("Recording event: {e}");
    }
}

#[test]
fn delayed_offer_requires_matching_checkpoint_and_never_resurrects_hud() -> Result<()> {
    use crate::{
        live::{State, Update},
        recordings,
    };
    let home = tempfile::tempdir()?;
    let feed = Feed::default();
    let mut rec = recordings::Recorder::open(home.path())?;
    let mut n = Night {
        number: 8,
        depth: Some(2),
        outcome: "Checkpoint".into(),
        ..Default::default()
    };
    feed.lock().unwrap().observe(1, Some(n.clone()), true);
    n.depth = Some(3);
    n.room_id = "F_Example".into();
    for room in ["F_Other", "F_Example", "F_Example"] {
        let live = State {
            room: room.into(),
            prompt: Some(Default::default()),
            ..Default::default()
        };
        receive(
            &feed,
            Some(&mut rec),
            Update::Frame(Box::new(Night {
                live: Some(live),
                ..n.clone()
            })),
        );
    }
    rec.observe(
        1,
        &Profile {
            current: Some(n.clone()),
            ..Default::default()
        },
    )?;
    feed.lock().unwrap().observe(1, Some(n), true);
    reconcile(&feed, Some(&mut rec));
    reconcile(&feed, Some(&mut rec));
    receive(&feed, Some(&mut rec), Update::Clear);
    assert!(feed.lock().unwrap().stream.is_none());
    drop(rec);
    let path = fs::read_dir(recordings::library(home.path()).originals)?
        .next()
        .unwrap()?
        .path();
    let rows = recordings::read(&fs::File::open(path)?)?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].live.as_ref().unwrap().room, "F_Example");
    Ok(())
}
#[test]
fn exclude_unrelated_and_duplicate_observations() -> Result<()> {
    use crate::{live::State, recordings};
    let temp = tempfile::tempdir()?;
    let mut rec = recordings::Recorder::open(temp.path())?;
    let base = Night {
        number: 278,
        depth: Some(6),
        seconds: Some(65),
        outcome: "Checkpoint".into(),
        ..Default::default()
    };
    rec.observe(
        1,
        &Profile {
            current: Some(base.clone()),
            ..Default::default()
        },
    )?;
    let mut n = Night {
        number: 278,
        depth: Some(6),
        seconds: Some(45),
        live: Some(State::default()),
        ..Default::default()
    };
    assert!(!attach(&mut n, &base));
    n.seconds = Some(80);
    assert!(!attach(
        &mut n,
        &Night {
            room_id: "F_Other".into(),
            ..base.clone()
        }
    ));
    assert!(attach(&mut n, &base));
    rec.event(2, &n)?;
    rec.event(1, &n)?;
    n.seconds = Some(85);
    rec.event(1, &n)?;
    n.spent_here = Some(2);
    rec.event(1, &n)?;
    n.number = 279;
    assert!(!attach(&mut n, &base));
    rec.event(1, &n)?;
    drop(rec);
    let file = fs::read_dir(recordings::library(temp.path()).originals)?
        .next()
        .unwrap()?
        .path();
    let rows = recordings::read(&fs::File::open(file)?)?;
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2].spent_here, Some(2));
    Ok(())
}

#[test]
fn existing_save_is_context_only_until_play() {
    let mut snap = Snapshot::default();
    let saved = Night {
        number: 278,
        outcome: "Checkpoint".into(),
        ..Default::default()
    };
    snap.observe(1, Some(saved.clone()), false);
    assert!(snap.checkpoint().is_none());
    assert_eq!(snap.night.as_ref(), Some(&saved));
    snap.observe(1, Some(saved.clone()), true);
    assert_eq!(snap.checkpoint(), Some(&saved));
    snap.observe(1, None, true);
    assert!(snap.checkpoint().is_none());
}

#[cfg(target_os = "macos")]
#[test]
fn native_overlay_never_falls_back_to_save_when_idle_or_stale() {
    let feed = Feed::default();
    let saved = Night {
        number: 278,
        outcome: "Checkpoint".into(),
        ..Default::default()
    };
    feed.lock().unwrap().observe(1, Some(saved), true);
    assert!(feed.lock().unwrap().hud(true).is_none());
    let run = Night {
        number: 279,
        live: Some(crate::live::State::default()),
        ..Default::default()
    };
    receive(
        &feed,
        None,
        crate::live::Update::Frame(Box::new(run.clone())),
    );
    {
        let mut data = feed.lock().unwrap();
        assert_eq!(data.hud(true), Some(&run));
        data.stream.as_mut().unwrap().0 -= std::time::Duration::from_secs(3);
        assert!(data.hud(true).is_none());
    }
    receive(&feed, None, crate::live::Update::Frame(Box::new(run)));
    receive(&feed, None, crate::live::Update::Clear);
    assert!(feed.lock().unwrap().hud(true).is_none());
}
