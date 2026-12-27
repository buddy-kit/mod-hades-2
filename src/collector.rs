use crate::{
    model::{self, Profile},
    paths, save,
};
use anyhow::{Context, Result, ensure};
use std::{fs, io::Write, path::Path};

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
