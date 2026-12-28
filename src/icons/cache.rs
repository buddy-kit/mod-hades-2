//! Private viewer cache. No package paths, game scripts or save data.
use super::*;
use crate::paths;
use std::io::Write;

pub static SOURCE: OnceLock<&str> = OnceLock::new();
const LIMIT: usize = 32 << 20;
const MAGIC: &[u8] = b"H2ART\x01";

fn encode(traits: &Catalog, art: &Art) -> Result<Vec<u8>> {
    let rows: Vec<_> = traits
        .iter()
        .map(|(id, t)| (id, &t.name, t.source, art.get(id).map(|img| img.size)))
        .collect();
    let meta = serde_json::to_vec(&rows)?;
    let mut bytes = MAGIC.to_vec();
    bytes.extend(u32::try_from(meta.len())?.to_be_bytes());
    bytes.extend(meta);
    for (id, _, _, _) in rows {
        if let Some(img) = art.get(id) {
            bytes.extend(img.pixels.iter().flat_map(|p| p.to_array()));
        }
    }
    Ok(bytes)
}

fn decode(mut data: &[u8]) -> Result<(Catalog, Art)> {
    ensure!(
        data.len() <= LIMIT && take(&mut data, MAGIC.len())? == MAGIC,
        "invalid icon cache"
    );
    let len = be(&mut data)?;
    ensure!(len <= 1 << 20, "oversized icon index");
    type Row = (String, String, String, Option<[usize; 2]>);
    let rows: Vec<Row> = serde_json::from_slice(take(&mut data, len)?)?;
    let mut traits = Catalog::new();
    let mut art = Art::new();
    for (id, name, group, size) in rows {
        ensure!(
            !id.is_empty()
                && id.len() <= 256
                && !traits.contains_key(&id)
                && !name.is_empty()
                && name.len() <= 512,
            "invalid trait"
        );
        let source = sources()
            .chain(["Reward"])
            .find(|&s| s == group)
            .context("unknown group")?;
        if let Some([w, h]) = size {
            ensure!(
                (1..=192).contains(&w) && (1..=192).contains(&h),
                "invalid icon size"
            );
            let pixels = take(&mut data, w * h * 4)?;
            art.insert(
                id.clone(),
                ColorImage::from_rgba_premultiplied([w, h], pixels),
            );
        }
        traits.insert(
            id,
            Trait {
                name,
                source,
                path: String::new(),
            },
        );
    }
    ensure!(data.is_empty() && !art.is_empty(), "invalid icon payload");
    Ok((traits, art))
}

fn read(path: &Path) -> Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    ensure!(file.metadata()?.is_file(), "expected an icon cache file");
    let mut data = Vec::new();
    file.take((LIMIT + 1) as u64).read_to_end(&mut data)?;
    Ok(data)
}

fn cached() -> Result<(Catalog, Art)> {
    decode(&read(&paths::art_cache()?)?)
}
pub fn init_catalog() {
    if let Some(c) = paths::content()
        .and_then(|root| catalog(&root).ok())
        .or_else(|| cached().ok().map(|v| v.0))
    {
        let _ = CATALOG.set(c);
    }
}
pub fn resolve() -> Result<(Catalog, Art, &'static str)> {
    if let Some(root) = paths::content()
        && let Ok(c) = catalog(&root)
    {
        if let Ok(images) = load(&root, &c) {
            return Ok((c, images, "local game"));
        }
        if let Ok((index, images)) = cached() {
            return Ok((index, images, "private cache"));
        }
        return Ok((c, Art::default(), "local game"));
    }
    let (index, images) = cached().context("no readable game or private icon cache")?;
    Ok((index, images, "private cache"))
}
pub fn install(input: Option<&Path>) -> Result<()> {
    let bytes = match input {
        Some(file) => read(file)?,
        None => {
            let root = paths::content().context("missing game content")?;
            let traits = catalog(&root)?;
            encode(&traits, &load(&root, &traits)?)?
        }
    };
    let (_, art) = decode(&bytes)?;
    let path = paths::art_cache()?;
    let dir = path.parent().context("missing cache directory")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(&bytes)?;
    tmp.persist(&path)?;
    println!("{} icons · {}", art.len(), path.display());
    Ok(())
}

#[test]
fn private_cache_includes_reward_previews() {
    let traits = Catalog::from([(
        "MaxManaDrop".into(),
        Trait {
            name: "Soul Tonic".into(),
            source: "Reward",
            path: String::new(),
        },
    )]);
    let images = Art::from([(
        "MaxManaDrop".into(),
        ColorImage::filled([4, 6], egui::Color32::WHITE),
    )]);
    let (index, art) = decode(&encode(&traits, &images).unwrap()).unwrap();
    assert_eq!(index["MaxManaDrop"].source, "Reward");
    assert_eq!(art, images);
}

#[test]
fn private_cache_validates_pixels_and_preserves_groups() {
    let id = String::from("ZeusWeaponBoon");
    let traits = Catalog::from([(
        id.clone(),
        Trait {
            name: "Heaven Strike".into(),
            source: "Zeus",
            path: "unused".into(),
        },
    )]);
    let images = Art::from([(
        id.clone(),
        ColorImage::filled(
            [3, 5],
            egui::Color32::from_rgba_premultiplied(10, 20, 30, 40),
        ),
    )]);
    let mut bytes = encode(&traits, &images).unwrap();
    let (index, art) = decode(&bytes).unwrap();
    assert_eq!(index[&id].source, "Zeus");
    assert_eq!(art[&id], images[&id]);
    for n in 0..bytes.len() {
        assert!(decode(&bytes[..n]).is_err());
    }
    bytes.push(0);
    assert!(decode(&bytes).is_err());
}
