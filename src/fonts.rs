//! Private font selection. Only the OFL faces are packaged.
use ab_glyph::{Font, FontRef};
use std::{path::Path, process::Command, sync::OnceLock};

pub const DISPLAY: &[u8] = include_bytes!("../assets/caesar-dressing/CaesarDressing-Regular.ttf");
pub const BOLD: &[u8] = include_bytes!("../assets/lato/Lato-Bold.ttf");
pub const REGULAR: &[u8] = include_bytes!("../assets/lato/Lato-Regular.ttf");

pub struct LocalFont {
    #[cfg(target_os = "macos")]
    pub path: std::path::PathBuf,
    pub bytes: Vec<u8>,
}

fn read_face(path: &Path) -> Option<LocalFont> {
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > 8 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let face = FontRef::try_from_slice(&bytes).ok()?;
    if face.height_unscaled() <= 0. || "Aa09".chars().any(|c| face.glyph_id(c).0 == 0) {
        return None;
    }
    Some(LocalFont {
        #[cfg(target_os = "macos")]
        path: path.to_owned(),
        bytes,
    })
}

fn p22_path(line: &str) -> Option<&Path> {
    let (name, file) = line.split_once('\t')?;
    let key = name.replace([' ', '-', '_'], "").to_ascii_lowercase();
    matches!(
        key.as_str(),
        "p22undergroundscheavy" | "p22undergroundheavysc"
    )
    .then_some(Path::new(file))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn installed() -> Option<LocalFont> {
    None
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn installed() -> Option<LocalFont> {
    #[cfg(target_os = "macos")]
    let output = Command::new(
        std::env::current_exe()
            .ok()?
            .with_file_name("hades2-vision"),
    )
    .arg("--list-underground")
    .output()
    .ok()?;
    #[cfg(target_os = "linux")]
    let output = Command::new("fc-list")
        .args(["-f", "%{postscriptname}\t%{file}\n"])
        .output()
        .ok()?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(p22_path)
        .find_map(read_face)
}

pub fn body() -> Option<&'static LocalFont> {
    static FONT: OnceLock<Option<LocalFont>> = OnceLock::new();
    FONT.get_or_init(|| match std::env::var_os("HADES2_P22_FONT") {
        Some(path) => read_face(Path::new(&path)),
        None => installed(),
    })
    .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_small_caps_weight_only() {
        let path = "/Local Fonts/P22.otf";
        for name in ["P22UndergroundSC-Heavy", "P22 Underground Heavy SC"] {
            assert_eq!(p22_path(&format!("{name}\t{path}")), Some(Path::new(path)));
        }
        for name in [
            "P22Underground-Heavy",
            "P22UndergroundSC-Book",
            "P22UndergroundPro-Heavy",
        ] {
            assert!(p22_path(&format!("{name}\t{path}")).is_none());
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
        assert_eq!(read_face(&file).unwrap().bytes, BOLD);
    }
}
