//! Read the player's GUI atlas. Never execute scripts or follow paths from a package.
use anyhow::{Context, Result, ensure};
use egui::ColorImage;
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::Path,
    sync::OnceLock,
};

pub const GODS: [&str; 10] = [
    "Aphrodite",
    "Apollo",
    "Ares",
    "Demeter",
    "Hephaestus",
    "Hera",
    "Hermes",
    "Hestia",
    "Poseidon",
    "Zeus",
];
pub mod cache;
fn sources() -> impl Iterator<Item = &'static str> {
    GODS.into_iter().chain([
        "Duo",
        "Staff",
        "Axe",
        "Lob",
        "Torch",
        "Dagger",
        "Suit",
        "Aspect",
        "Artemis",
        "Athena",
        "Hades",
        "Dionysus",
        "Icarus",
        "Keepsake",
        "Elementals",
        "Chaos",
        "Echo",
        "Spell",
        "Talent",
        "Store",
        "Arachne",
        "Circe",
        "Medea",
        "Narcissus",
    ])
}
pub struct Trait {
    pub name: String,
    pub source: &'static str,
    path: String,
}
pub type Catalog = HashMap<String, Trait>;
pub static CATALOG: OnceLock<Catalog> = OnceLock::new();
pub type Art = HashMap<String, ColorImage>;
pub static IMAGES: OnceLock<Art> = OnceLock::new();

fn quoted<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.trim()
        .strip_prefix(key)?
        .trim_start()
        .strip_prefix('=')?
        .trim_start()
        .strip_prefix('"')?
        .split_once('"')
        .map(|v| v.0)
}
fn pairs(path: &Path, key: &str, value: &str) -> Result<HashMap<String, String>> {
    let file = fs::read_to_string(path)?;
    let mut map = HashMap::new();
    let mut id = None;
    for line in file.lines() {
        if let Some(k) = quoted(line, key) {
            id = Some(k);
        } else if let Some(v) = quoted(line, value)
            && let Some(k) = id.take()
        {
            map.insert(k.to_owned(), v.to_owned());
        }
    }
    Ok(map)
}
fn display_name(name: &str) -> Option<String> {
    let mut plain = String::new();
    let mut rest = name;
    while let Some((text, tail)) = rest.split_once('{') {
        plain.push_str(text);
        let (tag, after) = tail.split_once('}')?;
        if !matches!(tag, "#Echo1" | "#Echo2" | "#Prev") {
            return None;
        }
        rest = after;
    }
    plain.push_str(rest);
    (!plain.trim().is_empty() && !plain.contains('}')).then_some(plain)
}

#[test]
fn echo_formatting_is_static_but_unresolved_variables_are_not() {
    assert_eq!(
        display_name("One {#Echo1}Two {#Prev}{#Echo2}Three").as_deref(),
        Some("One Two Three")
    );
    for s in ["{#Echo1}", "{value}", "{#Prev", "bad}"] {
        assert!(display_name(s).is_none());
    }
}

pub fn catalog(root: &Path) -> Result<Catalog> {
    let labels = pairs(
        &root.join("Game/Text/en/TraitText.en.sjson"),
        "Id",
        "DisplayName",
    )?;
    let animations = pairs(
        &root.join("Game/Animations/GUI_Boons_VFX.sjson"),
        "Name",
        "FilePath",
    )?;
    let mut map = Catalog::new();
    for source in sources() {
        let Ok(file) = fs::read_to_string(root.join(format!("Scripts/TraitData_{source}.lua")))
        else {
            continue;
        };
        let mut id = None;
        for line in file.lines() {
            if let Some(s) = line.strip_prefix('\t')
                && s.starts_with(char::is_alphabetic)
            {
                id = s.split_once('=').map(|p| p.0.trim());
            }
            if let Some(icon) = quoted(line, "Icon")
                && let Some(key) = id.take()
                && let Some(name) = labels.get(key).and_then(|v| display_name(v))
            {
                map.insert(
                    key.into(),
                    Trait {
                        name,
                        source,
                        path: animations.get(icon).cloned().unwrap_or_default(),
                    },
                );
            }
        }
    }
    ensure!(!map.is_empty(), "no trait data");
    // Reward previews live separately from boon and Keepsake animations.
    if let Ok(items) = pairs(
        &root.join("Game/Animations/Items_General_VFX.sjson"),
        "Name",
        "FilePath",
    ) {
        let mut reward = |id: &str, animation: &str, frame: &str| {
            if let Some(path) = items.get(animation) {
                map.insert(
                    id.to_owned(),
                    Trait {
                        name: crate::plans::label(id),
                        source: "Reward",
                        path: format!("{path}{frame}"),
                    },
                );
            }
        };
        for god in GODS {
            reward(
                &format!("{god}Upgrade"),
                &format!("BoonDrop{god}Preview"),
                "",
            );
        }
        for (id, animation) in [
            ("Story", "StoryPreview"),
            ("TalentDrop", "TalentDropPreview"),
            ("MaxHealthDrop", "RoomRewardMaxHealthDropPreview"),
            ("MaxManaDrop", "MaxManaDrop_Preview"),
            ("EmptyMaxHealth", "EmptyMaxHealthPreview"),
            ("StackUpgrade", "StackUpgradePreview"),
            ("WeaponUpgrade", "WeaponUpgradePreview"),
            ("HermesUpgrade", "HermesUpgradePreview"),
            ("GiftDrop", "GiftDropPreview"),
            ("SpellDrop", "SpellDropPreview"),
            ("Shop", "ShopPreview"),
            ("MoneyDrop", "MoneyDropPreview"),
            ("TrialUpgrade", "ChaosPreview"),
        ] {
            reward(id, animation, "");
        }
        // The animation points at a sequence. Use a single local atlas entry.
        for id in [
            "RoomRewardHealDrop",
            "MetaCardPointsCommonDrop",
            "MetaCurrencyDrop",
            "WeaponPointsRareDrop",
            "MixerFBossDrop",
            "MixerGBossDrop",
            "MixerHBossDrop",
            "MixerIBossDrop",
            "MixerNBossDrop",
            "MixerOBossDrop",
            "MixerPBossDrop",
            "MixerQBossDrop",
        ] {
            reward(id, id, "0001");
        }
        reward(
            "StoreRewardRandomStack",
            "RandomStackPreview",
            r"\PomSlice0001",
        );
        reward("ArmorBoost", "ArmorBoostPreview", r"\ArmorBoost0001");
    }
    Ok(map)
}

fn take<'a>(data: &mut &'a [u8], n: usize) -> Result<&'a [u8]> {
    let (a, b) = data.split_at_checked(n).context("truncated atlas")?;
    *data = b;
    Ok(a)
}
fn be(data: &mut &[u8]) -> Result<usize> {
    Ok(u32::from_be_bytes(take(data, 4)?.try_into()?) as usize)
}
fn string<'a>(data: &mut &'a [u8]) -> Result<&'a str> {
    let n = take(data, 1)?[0];
    ensure!(n < 128, "long texture name");
    Ok(std::str::from_utf8(take(data, n as usize)?)?)
}
struct Sprite<'a> {
    name: &'a str,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}
type Atlas<'a> = HashMap<&'a str, Vec<Sprite<'a>>>;
fn manifest<'a>(mut data: &'a [u8], wanted: &HashSet<&str>) -> Result<Atlas<'a>> {
    ensure!(take(&mut data, 4)? == [0, 0, 0, 7], "unsupported manifest");
    let mut map = Atlas::new();
    while data.first() == Some(&0xde) {
        take(&mut data, 1)?;
        let size = be(&mut data)?;
        let mut group = take(&mut data, size)?;
        ensure!(
            be(&mut group)? == 0x7fb1776b && be(&mut group)? == 4,
            "unsupported atlas"
        );
        let mut sprites = Vec::new();
        for _ in 0..be(&mut group)? {
            let name = string(&mut group)?;
            let [x, y, w, h] = [
                be(&mut group)?,
                be(&mut group)?,
                be(&mut group)?,
                be(&mut group)?,
            ];
            take(&mut group, 24)?;
            let flags = take(&mut group, 1)?[0];
            let count = be(&mut group)?;
            take(&mut group, count * 8)?;
            if flags & 2 == 0
                && wanted.contains(name)
                && (1..=192).contains(&w)
                && (1..=192).contains(&h)
            {
                sprites.push(Sprite { name, x, y, w, h });
            }
        }
        ensure!(take(&mut data, 1)? == [0xdd], "expected texture reference");
        let name = string(&mut data)?;
        if !sprites.is_empty() {
            map.insert(name, sprites);
        }
    }
    Ok(map)
}
fn crop(texture: &[u8], s: &Sprite) -> Result<ColorImage> {
    ensure!(
        texture.len() >= 30 && &texture[..6] == b"XNBw\x06\0",
        "unknown texture"
    );
    let word = |i: usize| u32::from_le_bytes(texture[i..i + 4].try_into().unwrap()) as usize;
    let (format, w, h) = (word(10), word(14), word(18));
    ensure!(
        matches!(format, 6 | 28) && w <= 8192 && h <= 8192 && s.x + s.w <= w && s.y + s.h <= h,
        "invalid sprite"
    );
    let mut rgba = vec![0; s.w * s.h * 4];
    for y in s.y / 4..(s.y + s.h).div_ceil(4) {
        for x in s.x / 4..(s.x + s.w).div_ceil(4) {
            let offset = 30 + (y * w.div_ceil(4) + x) * 16;
            let block = texture.get(offset..offset + 16).context("short BC block")?;
            let mut pixels = [0; 64];
            if format == 28 {
                bcdec_rs::bc7(block, &mut pixels, 16)
            } else {
                bcdec_rs::bc3(block, &mut pixels, 16)
            }
            for py in (4 * y).max(s.y)..(4 * y + 4).min(s.y + s.h) {
                for px in (4 * x).max(s.x)..(4 * x + 4).min(s.x + s.w) {
                    let i = ((py - s.y) * s.w + px - s.x) * 4;
                    let j = (py % 4 * 4 + px % 4) * 4;
                    rgba[i..i + 4].copy_from_slice(&pixels[j..j + 4]);
                }
            }
        }
    }
    Ok(ColorImage::from_rgba_premultiplied([s.w, s.h], &rgba))
}
pub fn load(root: &Path, traits: &Catalog) -> Result<Art> {
    let base = root.join("Packages/720p");
    let mut bytes = Vec::new();
    fs::File::open(base.join("GUI.pkg_manifest"))?
        .take(8 << 20)
        .read_to_end(&mut bytes)?;
    let wanted = traits
        .values()
        .map(|t| t.path.as_str())
        .filter(|path| !path.is_empty())
        .collect();
    let mut atlases = manifest(&bytes, &wanted)?;
    let mut pkg = std::io::BufReader::new(fs::File::open(base.join("GUI.pkg"))?);
    let mut header = [0; 4];
    pkg.read_exact(&mut header)?;
    ensure!(header == [32, 0, 0, 7], "unsupported GUI package");
    let mut found = HashMap::new();
    let mut chunk = vec![0; 32 << 20];
    for _ in 0..32 {
        if atlases.is_empty() {
            break;
        }
        let mut flag = [0];
        pkg.read_exact(&mut flag)?;
        let len = match flag[0] {
            1 => {
                pkg.read_exact(&mut header)?;
                let n = u32::from_be_bytes(header) as usize;
                ensure!(n <= chunk.len(), "oversized GUI chunk");
                let mut packed = vec![0; n];
                pkg.read_exact(&mut packed)?;
                lz4_flex::block::decompress_into(&packed, &mut chunk)?
            }
            0 => {
                pkg.read_exact(&mut chunk)?;
                chunk.len()
            }
            _ => break,
        };
        let mut data = &chunk[..len];
        while data.first() == Some(&0xad) {
            take(&mut data, 1)?;
            let name = string(&mut data)?;
            let size = be(&mut data)?;
            let texture = take(&mut data, size)?;
            if let Some(sprites) = atlases.remove(name) {
                for sprite in sprites {
                    if let Ok(img) = crop(texture, &sprite) {
                        found.insert(sprite.name, img);
                    }
                }
            }
        }
    }
    let images: Art = traits
        .iter()
        .filter_map(|(id, t)| Some((id.clone(), found.get(t.path.as_str())?.clone())))
        .collect();
    ensure!(!images.is_empty(), "no matching sprites");
    Ok(images)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_checked() {
        for n in 0..64 {
            assert!(manifest(&vec![0; n], &HashSet::new()).is_err());
        }
        assert!(
            crop(
                &[0; 30],
                &Sprite {
                    name: "test",
                    x: 0,
                    y: 0,
                    w: 1,
                    h: 1
                }
            )
            .is_err()
        );
    }
    #[test]
    fn catalog_selects_keepsakes_and_skips_mipmaps_and_unrelated_art() {
        let path = r"GUI\Screens\AwardMenu\Keepsake_58";
        let mut group = Vec::new();
        for word in [0x7fb1776bu32, 4, 4] {
            group.extend(word.to_be_bytes());
        }
        for (name, width, flags) in [
            (path, 98u32, 0),
            (path, 49, 2),
            (path, 193, 0),
            ("other", 60, 0),
        ] {
            group.push(name.len() as u8);
            group.extend(name.as_bytes());
            for word in [0, 0, width, 100] {
                group.extend(word.to_be_bytes());
            }
            group.extend([0; 24]);
            group.push(flags);
            group.extend([0; 4]);
        }
        let mut bytes = vec![0, 0, 0, 7, 0xde];
        bytes.extend((group.len() as u32).to_be_bytes());
        bytes.extend(group);
        bytes.extend([0xdd, 1, b'a']);
        let atlas = manifest(&bytes, &HashSet::from([path])).unwrap();
        assert_eq!(atlas["a"].len(), 1);
        assert_eq!(atlas["a"][0].name, path);
        assert_eq!(atlas["a"][0].w, 98);
    }

    #[test]
    fn misaligned_crop() {
        let mut raw = b"XNBw\x06\0".to_vec();
        for n in [46u32, 6, 4, 4, 1, 16] {
            raw.extend(n.to_le_bytes());
        }
        raw.extend([255, 255, 0, 0, 0, 0, 0, 0, 0, 248, 0, 248, 0, 0, 0, 0]);
        let img = crop(
            &raw,
            &Sprite {
                name: "test",
                x: 1,
                y: 2,
                w: 3,
                h: 2,
            },
        )
        .unwrap();
        assert_eq!(img.pixels, vec![egui::Color32::RED; 6]);
    }
}
