//! Private font selection. Only the OFL faces are packaged.
use ab_glyph::{Font, FontRef};
use std::{path::Path, sync::OnceLock};

pub const DISPLAY: &[u8] = include_bytes!("../assets/caesar-dressing/CaesarDressing-Regular.ttf");
pub const BOLD: &[u8] = include_bytes!("../assets/lato/Lato-Bold.ttf");
pub const REGULAR: &[u8] = include_bytes!("../assets/lato/Lato-Regular.ttf");

fn read_face(path: &Path) -> Option<Vec<u8>> {
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > 8 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let face = FontRef::try_from_slice(&bytes).ok()?;
    if face.height_unscaled() <= 0. || "Aa09".chars().any(|c| face.glyph_id(c).0 == 0) {
        return None;
    }
    Some(bytes)
}

fn is_p22(name: &str) -> bool {
    let key = name.replace([' ', '-', '_'], "").to_ascii_lowercase();
    matches!(
        key.as_str(),
        "p22undergroundscheavy" | "p22undergroundheavysc"
    )
}

#[cfg(target_os = "macos")]
fn installed() -> Option<Vec<u8>> {
    use core_text::{font, font_collection};
    font_collection::get_postscript_names()
        .iter()
        .find_map(|name| {
            let name = name.to_string();
            if !is_p22(&name) {
                return None;
            }
            let face = font::new_from_name(&name, 15.).ok()?;
            if face.postscript_name() != name {
                return None;
            }
            read_face(&face.url()?.to_path()?)
        })
}

#[cfg(target_os = "linux")]
fn installed() -> Option<Vec<u8>> {
    let output = std::process::Command::new("fc-list")
        .args(["-f", "%{postscriptname}\t%{file}\n"])
        .output()
        .ok()?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| {
            let (name, path) = line.split_once('\t')?;
            if !is_p22(name) {
                return None;
            }
            read_face(Path::new(path))
        })
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn installed() -> Option<Vec<u8>> {
    None
}

pub fn body() -> Option<&'static [u8]> {
    static FONT: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    FONT.get_or_init(|| match std::env::var_os("HADES2_P22_FONT") {
        Some(path) => read_face(Path::new(&path)),
        None => installed(),
    })
    .as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_small_caps_weight_only() {
        for name in ["P22UndergroundSC-Heavy", "P22 Underground Heavy SC"] {
            assert!(is_p22(name));
        }
        for name in [
            "P22Underground-Heavy",
            "P22UndergroundSC-Book",
            "P22UndergroundPro-Heavy",
        ] {
            assert!(!is_p22(name));
        }
    }
    #[test]
    fn invalid_or_missing_files_fall_back() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("font.otf");
        assert!(read_face(&file).is_none());
        std::fs::write(&file, b"broken").unwrap();
        assert!(read_face(&file).is_none());
        std::fs::write(&file, BOLD).unwrap();
        assert_eq!(read_face(&file).unwrap(), BOLD);
    }
}
