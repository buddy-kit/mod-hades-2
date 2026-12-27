use crate::{paths, recordings};
use anyhow::{Result, bail};
use buddy_net::{
    invites,
    replica::{Access, Catalog, DeviceStore, PeerService, Replica},
};
use std::{fs, path::Path, sync::Mutex, thread, time::Duration};

static SERVICE: PeerService = PeerService::new(|_, _| bail!("No remote settings configured"));
pub fn store() -> Result<DeviceStore> {
    if cfg!(test) || std::env::var_os("HADES2_BUDDY_HOME").is_some() {
        Ok(DeviceStore::at(paths::data()?.join("test-devices")))
    } else if let Some(dir) = std::env::var_os("BUDDY_DATA_DIR") {
        Ok(DeviceStore::at(Path::new(&dir).join("devices")))
    } else {
        DeviceStore::current()
    }
}
fn name() -> String {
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
pub fn worker(peer: &Replica) {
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
    p.prepare_pair_request()?;
    worker(&p);
    Ok(if rt.block_on(p.request_pair(&id, &code, &name()))? {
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
        ["id"] => println!("{}", p.id()?),
        ["serve"] => runtime()?.block_on(p.serve())?,
        ["sync"] => println!("{:?}", runtime()?.block_on(p.sync())?),
        ["enable", id] => p.enable_trusted(id)?,
        ["share", id] => p.set(id, Access::Share)?,
        ["follow", id] => p.set(id, Access::Follow)?,
        ["forget", id] => p.set(id, Access::Forget)?,
        _ => bail!("--peers id | serve | sync | enable ID | share ID | follow ID | forget ID"),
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
pub fn background() -> Worker {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let job = thread::spawn(move || {
        let Ok(root) = paths::data() else { return };
        let peer = replica().ok();
        let mut recorder = None;
        let mut watch = crate::collector::Watch::default();
        loop {
            if let Some(p) = &peer {
                worker(p)
            }
            if recorder.is_none() {
                recorder = recordings::Recorder::open(&root).ok();
            }
            if let Some(rec) = &mut recorder
                && let Ok(Some((slot, p))) = watch.poll()
                && let Err(e) = rec.observe(slot, &p)
            {
                eprintln!("Recorder: {e}");
            }
            if let Err(std::sync::mpsc::RecvTimeoutError::Disconnected) =
                rx.recv_timeout(Duration::from_secs(2))
            {
                if let Some(rec) = &mut recorder
                    && let Ok(Some((slot, p))) = watch.poll()
                {
                    let _ = rec.observe(slot, &p);
                }
                break;
            }
        }
    });
    Worker(Some(tx), Some(job))
}
