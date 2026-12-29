pub mod devices;
use crate::{paths, recordings};
use anyhow::{Result, bail};
use buddy_net::{
    invites,
    replica::{Access, Catalog, DeviceStore, PeerService, Replica},
};
use std::{fs, path::Path, sync::Mutex, thread, time::Duration};

// An explicit per-device grant controls a single HUD override, never the build library.
static SERVICE: PeerService = PeerService::new(|id, body| {
    let p = replica()?;
    apply(&paths::data()?, id, body, p.settings_editors().contains(id))
});
fn apply(root: &Path, id: &str, body: &[u8], allowed: bool) -> Result<Vec<u8>> {
    use std::io::Write;
    if !allowed {
        return Ok(b"denied".to_vec());
    }
    let Ok(build) = serde_json::from_slice::<crate::builds::Build>(body) else {
        return Ok(b"invalid".to_vec());
    };
    if build.validate().is_err() {
        return Ok(b"invalid".to_vec());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(root)?;
    serde_json::to_writer(&mut tmp, &(id, build))?;
    tmp.flush()?;
    tmp.persist(root.join("overlay-path.json"))?;
    Ok(b"applied".to_vec())
}
pub fn incoming() -> Option<crate::builds::Build> {
    let path = paths::data().ok()?.join("overlay-path.json");
    if path.metadata().ok()?.len() > 2048 {
        return None;
    }
    let (id, b): (String, crate::builds::Build) =
        serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    b.validate().ok()?;
    replica()
        .ok()?
        .settings_editors()
        .contains(&id)
        .then_some(b)
}
pub fn clear() -> Result<()> {
    let path = paths::data()?.join("overlay-path.json");
    if path.try_exists()? {
        fs::remove_file(path)?;
    }
    Ok(())
}
pub fn overlay() -> Option<crate::builds::Build> {
    incoming().or_else(|| crate::builds::Book::load().ok()?.selected().cloned())
}
pub fn send(p: &Replica, id: &str, b: &crate::builds::Build) -> Result<String> {
    let body = serde_json::to_vec(b)?;
    let response = if managed() {
        runtime()?.block_on(client()?.settings(id, &body))?
    } else {
        runtime()?.block_on(SERVICE.request(p, id, &body))?
    };
    Ok(match response.as_slice() {
        b"applied" => "Build applied to the other device’s overlay",
        b"denied" => "Enable overlay changes on the receiving device first",
        _ => "Build rejected",
    }
    .into())
}
#[test]
fn overlay_grant_is_separate() {
    let t = tempfile::tempdir().unwrap();
    let b = crate::builds::Build {
        name: "Test".into(),
        aspect: "StaffSelfHitAspect".into(),
        boons: vec!["ZeusWeaponBoon".into()],
        hammers: vec![],
    };
    let data = serde_json::to_vec(&b).unwrap();
    assert_eq!(apply(t.path(), "device", &data, false).unwrap(), b"denied");
    assert_eq!(apply(t.path(), "device", b"{}", true).unwrap(), b"invalid");
    assert_eq!(fs::read_dir(t.path()).unwrap().count(), 0);
    assert_eq!(apply(t.path(), "device", &data, true).unwrap(), b"applied");
    assert!(t.path().join("overlay-path.json").exists());
    assert!(!t.path().join("builds-v1.json").exists());
}

pub fn store() -> Result<DeviceStore> {
    if cfg!(test) || std::env::var_os("HADES2_BUDDY_HOME").is_some() {
        Ok(DeviceStore::at(paths::data()?.join("test-devices")))
    } else if let Some(dir) = std::env::var_os("BUDDY_DATA_DIR") {
        Ok(DeviceStore::at(Path::new(&dir).join("devices")))
    } else {
        DeviceStore::current()
    }
}
pub fn name() -> String {
    store().map(|s| s.name()).unwrap_or_else(|_| "Buddy".into())
}
pub fn replica() -> Result<Replica> {
    let root = paths::data()?;
    Ok(
        Replica::new(root.join("recording-peers"), recordings::library(&root))
            .with_devices(store()?)?
            .with_device_name(name)
            .with_service(&SERVICE)
            .with_catalog(Catalog {
                export: |dir| {
                    let mut active = 0u32;
                    let mut archived = 0u32;
                    let lib = recordings::library(Path::new(""));
                    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                        let n = e.file_name();
                        let n = n.to_string_lossy();
                        active += u32::from((lib.live.as_ref().unwrap().accept)(&n));
                        archived += u32::from((lib.accept)(&n));
                    }
                    Ok(serde_json::to_vec(&(active, archived))?)
                },
                validate: |b| {
                    serde_json::from_slice::<(u32, u32)>(b)?;
                    Ok(())
                },
            }),
    )
}
pub fn runtime() -> Result<tokio::runtime::Runtime> {
    Ok(tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?)
}
fn managed() -> bool {
    std::env::var_os("BUDDY_NETWORK_HOST").is_some()
}
fn client() -> Result<buddy_net::local::Client> {
    Ok(buddy_net::local::Client::new(
        &paths::data()?.join("recording-peers"),
    ))
}
pub fn host() -> Result<()> {
    let dir = paths::data()?.join("recording-peers");
    runtime()?.block_on(buddy_net::local::adapter(replica()?, &dir))
}
pub fn invite(p: &Replica) -> Result<invites::Published> {
    if managed() {
        return runtime()?.block_on(client()?.invite());
    }
    let i = runtime()?.block_on(p.open_pairing())?;
    worker(p);
    Ok(i)
}
pub fn pending(p: &Replica) -> Option<buddy_net::replica::PairRequest> {
    if managed() {
        runtime().ok()?.block_on(client().ok()?.pending()).ok()?
    } else {
        p.incoming_pair()
    }
}
pub fn answer(p: &Replica, req: &buddy_net::replica::PairRequest, allow: bool) -> Result<()> {
    if managed() {
        runtime()?.block_on(client()?.answer(req, allow))
    } else {
        p.answer_pair(req, allow)
    }
}
pub fn worker(peer: &Replica) {
    if managed() {
        return;
    }
    static JOB: Mutex<Option<thread::JoinHandle<()>>> = Mutex::new(None);
    let Ok(mut job) = JOB.lock() else { return };
    if job.as_ref().is_some_and(|j| !j.is_finished())
        || (!peer.configured() && !peer.pairing_active())
    {
        return;
    }
    let p = peer.clone();
    *job = Some(thread::spawn(move || {
        if let Err(e) = runtime().and_then(|rt| rt.block_on(p.serve())) {
            eprintln!("Sync unavailable: {e}");
        }
    }));
}
pub fn connect(p: Replica, code: String) -> Result<String> {
    let rt = runtime()?;
    let code = invites::normalize(&code)?;
    let id = rt.block_on(invites::resolve(invites::Scope::Device, &code))?;
    let accepted = if managed() {
        rt.block_on(client()?.pair(&id, &code, &name()))?
    } else {
        p.prepare_pair_request()?;
        worker(&p);
        rt.block_on(p.request_pair(&id, &code, &name()))?
    };
    Ok(if accepted {
        "Device paired"
    } else {
        "Request declined"
    }
    .into())
}
pub fn command(args: &[std::ffi::OsString]) -> Result<()> {
    let p = replica()?;
    let args: Vec<_> = args.iter().filter_map(|s| s.to_str()).collect();
    match args.as_slice() {
        ["health"] => {
            runtime()?.block_on(client()?.ping())?;
            println!("Hades II network adapter ready");
        }
        ["id"] => println!("{}", p.id()?),
        ["list"] => {
            let local = name();
            println!("{local} · This device");
            for d in devices::list(&p, &local)? {
                println!("{} · {}", d.label, d.status());
            }
        }
        ["serve"] => runtime()?.block_on(p.serve())?,
        ["sync"] => println!("{:?}", runtime()?.block_on(p.sync())?),
        ["enable", id] => p.enable_trusted(id)?,
        ["share", id] => p.set(id, Access::Share)?,
        ["follow", id] => p.set(id, Access::Follow)?,
        ["forget", id] => p.set(id, Access::Forget)?,
        _ => {
            bail!(
                "--peers health | id | list | serve | sync | enable ID | share ID | follow ID | forget ID"
            )
        }
    }
    Ok(())
}

pub struct Worker(
    Option<std::sync::mpsc::Sender<()>>,
    Option<thread::JoinHandle<()>>,
);
impl Drop for Worker {
    fn drop(&mut self) {
        self.0.take();
        if let Some(h) = self.1.take() {
            let _ = h.join();
        }
    }
}
pub fn desktop() -> Option<Worker> {
    (!managed()).then(|| background(true, Default::default()))
}
pub fn background(sync: bool, feed: crate::collector::Feed) -> Worker {
    watch(sync, feed, None)
}
pub fn watch(
    sync: bool,
    feed: crate::collector::Feed,
    events: Option<std::sync::mpsc::Receiver<crate::live::Update>>,
) -> Worker {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let job = thread::spawn(move || {
        let Ok(root) = paths::data() else { return };
        let peer = sync.then(|| replica().ok()).flatten();
        let mut recorder = None;
        let start = std::time::SystemTime::now();
        let mut first = true;
        let mut watch = crate::collector::Watch::default();
        loop {
            if let Some(p) = &peer {
                worker(p)
            }
            if recorder.is_none()
                && let Ok(rec) = recordings::Recorder::open(&root)
            {
                recorder = Some(rec);
                watch = crate::collector::Watch::default();
            }
            match watch.poll() {
                Ok(Some((slot, p))) => {
                    let active = !watch.predates(start);
                    let mut recorded = true;
                    if let Some(rec) = &mut recorder {
                        if first && watch.predates(start) {
                            rec.prime(slot, &p);
                        } else if let Err(e) = rec.observe(slot, &p) {
                            eprintln!("Recorder: {e}");
                            watch = Default::default();
                            recorded = false;
                        }
                        first = false;
                    }
                    feed.lock().unwrap().observe(slot, p.current, active);
                    if recorded {
                        crate::collector::reconcile(&feed, recorder.as_mut());
                    }
                }
                Err(_) => {
                    watch = crate::collector::Watch::default();
                    feed.lock().unwrap().observe(0, None, false);
                }
                _ => (),
            }
            let until = std::time::Instant::now() + Duration::from_millis(750);
            let stop = loop {
                if let Some(events) = &events {
                    for update in events.try_iter().take(32) {
                        crate::collector::receive(&feed, recorder.as_mut(), update);
                    }
                }
                let wait = until.saturating_duration_since(std::time::Instant::now());
                if wait.is_zero() {
                    break false;
                }

                let wait = if events.is_some() {
                    wait.min(Duration::from_millis(65))
                } else {
                    wait
                };
                if rx
                    .recv_timeout(wait)
                    .is_err_and(|e| e == std::sync::mpsc::RecvTimeoutError::Disconnected)
                {
                    break true;
                }
            };
            if stop {
                if let Some(events) = &events {
                    for update in events.try_iter().take(128) {
                        crate::collector::receive(&feed, recorder.as_mut(), update);
                    }
                }
                if let Some(rec) = &mut recorder
                    && let Ok(Some((slot, p))) = watch.poll()
                {
                    if let Err(e) = rec.observe(slot, &p) {
                        eprintln!("Final checkpoint: {e}");
                    } else {
                        feed.lock().unwrap().observe(slot, p.current, true);
                        crate::collector::reconcile(&feed, Some(rec));
                    }
                }
                break;
            }
        }
    });
    Worker(Some(tx), Some(job))
}
