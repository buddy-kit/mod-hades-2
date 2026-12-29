//! One newline per checkpoint or observed game event. Completed segments never change.
use crate::model::{Night, Profile};
use anyhow::{Context, Result, ensure};
use buddy_net::recordings::{Library, Live};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

fn valid(s: &str, ext: &str) -> bool {
    s.strip_prefix("night-")
        .and_then(|s| s.strip_suffix(ext))
        .is_some_and(|s| {
            (6..=72).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
}
pub fn library(root: &Path) -> Library {
    Library {
        protocol: b"buddy/hades2/recordings/1",
        originals: root.join("library/recordings"),
        cache: root.join("paired"),
        accept: |s| valid(s, ".archive"),
        validate: |f| read(f).map(drop),
        live: Some(Live {
            accept: |s| valid(s, ".jsonl"),
            completed_name: |s| {
                s.strip_suffix(".jsonl")
                    .map(|stem| format!("{stem}.archive"))
            },
            validate: |f| read(f).map(drop),
        }),
    }
}
pub fn read(f: &File) -> Result<Vec<Night>> {
    ensure!(f.metadata()?.len() <= 16 << 20, "segment too large");
    let mut rows: Vec<Night> = vec![];
    let mut reader = BufReader::new(f);
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        ensure!(
            line.ends_with(b"\n") && line.len() <= 256 << 10 && rows.len() < 512,
            "invalid checkpoint row"
        );
        let n: Night = serde_json::from_slice(&line)?;
        validate(&n)?;
        ensure!(
            rows.first().is_none_or(|r| r.number == n.number),
            "mixed nights"
        );
        rows.push(n);
    }
    ensure!(!rows.is_empty(), "empty segment");
    Ok(rows)
}
fn validate(n: &Night) -> Result<()> {
    ensure!(
        n.number > 0
            && n.combat.as_ref().is_none_or(crate::combat::Combat::valid)
            && n.traits.len() <= 512
            && n.live
                .as_ref()
                .and_then(|l| l.prompt.as_ref())
                .is_none_or(|p| {
                    let d = &p.decision;
                    d.options.len() <= 32
                        && d.options.iter().all(crate::model::Offer::valid_details)
                        && d.held.len() <= 512
                        && d.prices.len() <= 32
                        && p.health_costs.len() <= 32
                        && p.estimates.len() <= d.options.len()
                        && p.estimates.iter().all(|s| s.len() <= 160)
                        && p.best.as_ref().is_none_or(|a| a.index < d.options.len())
                })
            && n.screens.len() <= 256
            && n.screens.iter().all(|s| s.options.len() <= 32
                && s.options.iter().all(crate::model::Offer::valid_details)),
        "invalid night"
    );
    Ok(())
}

// Only the lock holder recovers interrupted local streams. The wire reader stays strict.
fn recover(path: &Path) -> Result<()> {
    let source = File::open(path)?;
    if read(&source).is_ok() {
        return finish(path);
    }
    ensure!(source.metadata()?.len() <= 16 << 20, "oversize recovery");
    let bytes = fs::read(path)?;
    let cut = bytes
        .iter()
        .rposition(|b| *b == b'\n')
        .context("no complete frames")?
        + 1;
    ensure!(cut < bytes.len(), "invalid complete frame");
    let dir = path.parent().unwrap();
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(&bytes[..cut])?;
    tmp.as_file().sync_all()?;
    read(&File::open(tmp.path())?)?;
    let backups = dir.parent().unwrap().join("interrupted");
    fs::create_dir_all(&backups)?;
    let backup = backups.join(path.file_name().unwrap());
    fs::hard_link(path, &backup)?;
    tmp.persist_noclobber(path.with_extension("archive"))?;
    fs::remove_file(path)?;
    Ok(())
}
fn finish(path: &Path) -> Result<()> {
    let target = path.with_extension("archive");
    fs::hard_link(path, target)?;
    fs::remove_file(path)?;
    Ok(())
}
pub fn rolled_back(prev: &Night, n: &Night) -> bool {
    prev.depth.zip(n.depth).is_some_and(|(a, b)| b < a)
        || prev
            .seconds
            .zip(n.seconds)
            .is_some_and(|(a, b)| b.saturating_add(2) < a)
        || (!prev.weapon.is_empty() && !n.weapon.is_empty() && prev.weapon != n.weapon)
        || (!prev.aspect.is_empty() && !n.aspect.is_empty() && prev.aspect != n.aspect)
}

pub struct Recorder {
    _lock: File,
    dir: PathBuf,
    active: Option<(u32, PathBuf, Night, usize)>,
    checkpoint: Option<(u32, Night)>,
    pending: Option<(u32, Night)>,
}
impl Recorder {
    pub fn open(root: &Path) -> Result<Self> {
        let dir = library(root).originals;
        fs::create_dir_all(&dir)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(root.join("recorder.lock"))?;
        lock.try_lock().context("another recorder is active")?;
        for e in fs::read_dir(&dir)?.flatten() {
            let path = e.path();
            if valid(&e.file_name().to_string_lossy(), ".jsonl")
                && e.file_type()?.is_file()
                && let Err(e) = recover(&path)
            {
                eprintln!("Preserving unfinished recording: {e}");
            }
        }
        Ok(Self {
            _lock: lock,
            dir,
            active: None,
            checkpoint: None,
            pending: None,
        })
    }
    // A save already present at launch is context until the game advances.
    pub fn prime(&mut self, slot: u32, p: &Profile) {
        self.checkpoint = p.current.clone().map(|n| (slot, n));
        self.pending = p.current.clone().map(|n| (slot, n));
    }
    fn close(&mut self) -> Result<()> {
        if let Some((_, path, _, _)) = &self.active {
            finish(path)?;
        }
        self.active = None;
        Ok(())
    }
    fn append(&mut self, slot: u32, n: &Night) -> Result<()> {
        validate(n)?;
        let mut row = serde_json::to_vec(n)?;
        row.push(b'\n');
        ensure!(row.len() <= 256 << 10, "large checkpoint");
        if let Some((_, p, last, count)) = &self.active {
            if last == n {
                return Ok(());
            }
            if *count >= 512 || p.metadata()?.len() + row.len() as u64 > 16 << 20 {
                self.close()?;
            }
        }
        if let Some((_, p, last, count)) = &mut self.active {
            let mut file = File::options().append(true).open(&*p)?;
            let len = file.metadata()?.len();
            if let Err(e) = file.write_all(&row) {
                if file.set_len(len).is_err() {
                    self.active = None;
                }
                return Err(e.into());
            }
            *last = n.clone();
            *count += 1;
        } else {
            let mut f = tempfile::Builder::new()
                .prefix("night-")
                .rand_bytes(14)
                .suffix(".jsonl")
                .tempfile_in(&self.dir)?;
            f.write_all(&row)?;
            let (_, path) = f.keep()?;
            self.active = Some((slot, path, n.clone(), 1));
        }
        Ok(())
    }
    pub fn event(&mut self, slot: u32, n: &Night) -> Result<()> {
        if n.live.is_some()
            && self
                .pending
                .as_ref()
                .is_some_and(|(s, prev)| *s == slot && prev.number == n.number)
            && let Some((_, prev)) = self.pending.take()
        {
            self.append(slot, &prev)?;
        }
        if let Some((old, _, prev, _)) = &self.active
            && *old == slot
            && prev.number == n.number
            && n.live.is_some()
        {
            if prev.live == n.live
                && prev.defiance == n.defiance
                && prev.spent_total == n.spent_total
                && prev.depth == n.depth
                && prev.traits == n.traits
                && prev.spent_here == n.spent_here
                && prev.health == n.health
                && prev.combat.as_ref().and_then(|c| c.armor)
                    == n.combat.as_ref().and_then(|c| c.armor)
                && prev.combat.as_ref().and_then(|c| c.available_mana)
                    == n.combat.as_ref().and_then(|c| c.available_mana)
                && ((prev.combat == n.combat)
                    || n.seconds
                        .zip(prev.seconds)
                        .is_some_and(|(t, s)| t.saturating_sub(s) < 10))
            {
                return Ok(());
            }
            self.append(slot, n)?;
        }
        Ok(())
    }
    pub fn observe(&mut self, slot: u32, p: &Profile) -> Result<()> {
        if let Some((old, prev)) = &self.checkpoint
            && *old == slot
            && let Some(n) = &p.current
            && prev.number == n.number
            && rolled_back(prev, n)
        {
            self.close()?;
            self.pending = None;
        }
        self.checkpoint = p.current.clone().map(|n| (slot, n));
        if let Some((old, base)) = self.pending.take()
            && old == slot
            && let Some(current) = &p.current
            && base.number == current.number
        {
            if current == &base {
                self.pending = Some((old, base));
                return Ok(());
            }
            if current.depth >= base.depth && current.seconds >= base.seconds {
                self.append(slot, &base)?;
            }
        }
        if let Some((old, _, n, _)) = &self.active
            && (*old != slot || p.current.as_ref().is_none_or(|c| c.number != n.number))
        {
            if *old == slot
                && let Some(end) = p.history.iter().find(|h| h.number == n.number)
            {
                self.append(slot, end)?;
            }
            self.close()?;
        }
        if let Some(n) = &p.current {
            self.append(slot, n)?;
        }
        Ok(())
    }
}
impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interruption_recovers_only_valid_rows_without_overwriting_history() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path();
        let dir = library(root).originals;
        fs::create_dir_all(&dir)?;
        let path = dir.join("night-abc123.jsonl");
        let mut bytes = serde_json::to_vec(&Night {
            number: 42,
            ..Default::default()
        })?;
        bytes.extend_from_slice(b"\n{\"num");
        fs::write(&path, &bytes)?;
        assert!(read(&File::open(&path)?).is_err());
        let bad = dir.join("night-bad123.jsonl");
        fs::write(&bad, b"{}\n{")?;
        drop(Recorder::open(root)?);
        assert_eq!(
            fs::read(root.join("library/interrupted/night-abc123.jsonl"))?,
            bytes
        );
        assert!(!path.exists());
        assert_eq!(fs::read(&bad)?, b"{}\n{");
        let archive = path.with_extension("archive");
        let rows = read(&File::open(&archive)?)?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].number, 42);
        fs::write(
            &path,
            serde_json::to_string(&Night {
                number: 43,
                ..Default::default()
            })? + "\n",
        )?;
        drop(Recorder::open(root)?);
        assert_eq!(read(&File::open(&archive)?)?, rows);
        assert!(path.exists());
        Ok(())
    }
    #[test]
    fn preexisting_save_alone_never_creates_a_replay() -> Result<()> {
        let t = tempfile::tempdir()?;
        let mut r = Recorder::open(t.path())?;
        let mut p = Profile {
            current: Some(Night {
                number: 8,
                ..Default::default()
            }),
            ..Default::default()
        };
        r.prime(1, &p);
        r.observe(1, &p)?;
        assert_eq!(fs::read_dir(&r.dir)?.count(), 0);
        p.current.as_mut().unwrap().depth = Some(2);
        r.observe(1, &p)?;
        assert_eq!(r.active.as_ref().unwrap().3, 2);
        Ok(())
    }
    #[test]
    fn fast_hits_survive_sampling_and_rollback_begins_another_segment() -> Result<()> {
        let home = tempfile::tempdir()?;
        let mut r = Recorder::open(home.path())?;
        let mut n = Night {
            number: 8,
            depth: Some(7),
            seconds: Some(42),
            ..Default::default()
        };
        let mut p = Profile {
            current: Some(n.clone()),
            ..Default::default()
        };
        r.observe(1, &p)?;
        n.live = Some(Default::default());
        for hp in [119, 110, 110, 113] {
            n.health = Some([hp, 120]);
            r.event(1, &n)?;
        }
        let path = r.active.as_ref().unwrap().1.clone();
        p.current.as_mut().unwrap().depth = Some(2);
        r.observe(1, &p)?;
        assert_eq!(read(&File::open(path.with_extension("archive"))?)?.len(), 4);
        assert_eq!(r.active.as_ref().unwrap().3, 1);
        Ok(())
    }
    #[test]
    fn live_to_immutable() -> Result<()> {
        let t = tempfile::tempdir()?;
        let mut r = Recorder::open(t.path())?;
        assert!(Recorder::open(t.path()).is_err());
        let mut p = Profile {
            current: Some(Night {
                number: 42,
                ..Default::default()
            }),
            ..Default::default()
        };
        r.observe(1, &p)?;
        r.observe(1, &p)?;
        let path = r.active.as_ref().unwrap().1.clone();
        assert!(valid(path.file_name().unwrap().to_str().unwrap(), ".jsonl"));
        p.current.as_mut().unwrap().depth = Some(2);
        r.observe(1, &p)?;
        assert_eq!(read(&File::open(&path)?)?.len(), 2);
        let mut n = p.current.take().unwrap();
        n.outcome = "Cleared".into();
        p.history.push(n);
        r.observe(1, &p)?;
        assert!(!path.exists());
        assert_eq!(read(&File::open(path.with_extension("archive"))?)?.len(), 3);
        assert!(!valid("night-../private.jsonl", ".jsonl"));
        Ok(())
    }
}
#[cfg(test)]
#[tokio::test]
async fn isolated_quic_replay() -> Result<()> {
    use buddy_net::{
        loopback,
        recordings::{pull, pull_live, reply_authorized},
    };
    use iroh::{SecretKey, address_lookup::memory::MemoryLookup};
    use std::collections::BTreeSet;
    let routes = MemoryLookup::new();
    let (host, mut rx) = loopback::open(SecretKey::generate(), routes.clone()).await?;
    let (viewer, _) = loopback::open(SecretKey::generate(), routes).await?;
    let home = tempfile::tempdir()?;
    let remote = tempfile::tempdir()?;
    let sender = library(home.path());
    let dest = library(remote.path());
    let peer = viewer.local_id();
    assert!(reply_authorized(&sender, &peer, &BTreeSet::new(), b"\"LiveList\"").is_err());
    let server = tokio::spawn(async move {
        let allowed = BTreeSet::from([peer]);
        while let Some(req) = rx.recv().await {
            if let Ok(bytes) = reply_authorized(&sender, &req.peer, &allowed, &req.bytes) {
                let _ = req.reply.send(bytes);
            }
        }
    });
    let mut writer = Recorder::open(home.path())?;
    let mut p = Profile {
        current: Some(Night {
            number: 12,
            ..Default::default()
        }),
        ..Default::default()
    };
    writer.observe(1, &p)?;
    let id = host.local_id();
    let local = writer.active.as_ref().unwrap().1.clone();
    let cached = dest
        .cache
        .join(&id)
        .join("recordings")
        .join(local.file_name().unwrap());
    assert_eq!(pull_live(&viewer, &id, &dest).await?, 1);
    assert_eq!(read(&File::open(&cached)?)?.len(), 1);
    p.current.as_mut().unwrap().depth = Some(4);
    writer.observe(1, &p)?;
    assert_eq!(pull_live(&viewer, &id, &dest).await?, 1);
    assert_eq!(read(&File::open(&cached)?)?[1].depth, Some(4));
    drop(writer);
    assert_eq!(pull(&viewer, &id, &dest).await?, 1);
    assert!(!cached.exists());
    assert!(cached.with_extension("archive").is_file());
    server.abort();
    Ok(())
}
