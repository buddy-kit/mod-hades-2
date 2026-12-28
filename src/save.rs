//! The checkpoint is data. Never load a Lua runtime or write to a game path.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;

const LIMIT: usize = 32 * 1024 * 1024;
#[derive(Clone, Copy, PartialEq)]
enum Field {
    Skip,
    Root,
    Game,
    History,
    Run,
    Room,
    Hero,
    All,
}
impl Field {
    fn child(self, key: &str) -> Self {
        use Field::*;
        match (self, key) {
            (Root, "Revision")
            | (
                Hero,
                "Weapons" | "Traits" | "Health" | "MaxHealth" | "Mana" | "MaxMana"
                | "ReserveManaSources" | "HealthBuffer" | "LastStands" | "MaxLastStands"
                | "LastStandsUsed",
            ) => All,
            (Root, "GameState") => Game,
            (Game, "RunHistory") => History,
            (Root, "CurrentRun") | (History, _) => Run,
            (Run, "Hero") => Hero,
            (Run, "CurrentRoom") => Room,
            (
                Room,
                "Name" | "ChosenRewardType" | "ForceLootName" | "ExitsUnlocked" | "OfferedRewards"
                | "ExitDoorRooms" | "UnavailableDoors" | "LastStandsUsed",
            ) => All,
            (Run, "NextRewardStoreName") => All,
            (
                Run,
                "RunResult"
                | "Cleared"
                | "KilledByName"
                | "EndingRoomName"
                | "RunDepthCache"
                | "ShrinePointsCache"
                | "WeaponsCache"
                | "TraitCache"
                | "GameplayTime"
                | "BiomesReached"
                | "LootChoiceHistory"
                | "EncounterDepth"
                | "Revision"
                | "TotalDamageTaken"
                | "DamageDealtByHeroRecord"
                | "DamageDealtByEnemiesRecord"
                | "DamageTakenFromRecord"
                | "WeaponsFiredRecord",
            ) => All,
            (All, _) => All,
            _ => Skip,
        }
    }
}
struct Reader<'a> {
    bytes: &'a [u8],
    left: usize,
}
impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            left: 3_000_000,
        }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (part, rest) = self.bytes.split_at_checked(n).context("incomplete save")?;
        self.bytes = rest;
        Ok(part)
    }
    fn count(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?) as usize)
    }
    fn string(&mut self) -> Result<&'a [u8]> {
        let n = self.count()?;
        self.take(n)
    }
    fn lua(&mut self, depth: usize, field: Field) -> Result<Value> {
        ensure!(depth < 96 && self.left > 0, "Lua table budget exceeded");
        self.left -= 1;
        let keep = field != Field::Skip;
        let tag = self.take(1)?[0];
        let v = match tag {
            b'T' => {
                let n = self.count()? + self.count()?;
                ensure!(n <= 500_000, "oversize table");
                let mut t = serde_json::Map::new();
                for _ in 0..n {
                    let k = self.lua(depth + 1, if keep { Field::All } else { Field::Skip })?;
                    let key = match k {
                        Value::String(k) => k,
                        Value::Number(n) => n.as_f64().unwrap().to_string(),
                        _ => String::new(),
                    };
                    let select = field.child(&key);
                    let v = self.lua(depth + 1, select)?;
                    if select != Field::Skip {
                        t.insert(key, v);
                    }
                }
                Value::Object(t)
            }
            b'S' => {
                let bytes = self.string()?;
                if keep {
                    Value::String(String::from_utf8_lossy(bytes).into_owned())
                } else {
                    Value::Null
                }
            }
            b'N' => {
                let f = f64::from_le_bytes(self.take(8)?.try_into()?);
                if keep { json!(f) } else { Value::Null }
            }
            b'0' => Value::Bool(false),
            b'1' => Value::Bool(true),
            b'-' => Value::Null,
            _ => bail!("unknown Lua tag {tag}"),
        };
        Ok(v)
    }
}
pub fn read(path: &Path) -> Result<Value> {
    let mut data = Vec::new();
    std::fs::File::open(path)?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut data)?;
    decode(&data)
}
fn decode(data: &[u8]) -> Result<Value> {
    ensure!(data.len() <= LIMIT, "oversize checkpoint");
    let mut h = Reader::new(data);
    ensure!(h.take(4)? == b"SGB1", "expected SGB1");
    ensure!(
        h.count()? == adler2::adler32_slice(&data[8..]) as usize,
        "checkpoint checksum mismatch"
    );
    let padding = match h.count()? & 65535 {
        17 => 18,
        18 => 22,
        v => bail!("unsupported Hades II format {v}"),
    };
    h.take(8)?;
    h.string()?;
    h.take(padding)?;
    let n = h.count()?;
    ensure!(n < 100_000, "oversize header");
    for _ in 0..n {
        h.string()?;
    }
    h.string()?;
    h.string()?;
    let packed = h.string()?;
    ensure!(h.bytes.is_empty(), "trailing save data");
    let mut buf = vec![0; LIMIT];
    let size = lz4_flex::block::decompress_into(packed, &mut buf)
        .map_err(|_| anyhow::anyhow!("invalid LZ4 checkpoint"))?;
    let mut body = Reader::new(&buf[..size]);
    ensure!(body.take(1)? == [1], "expected one Lua value");
    let v = body.lua(0, Field::Root)?;
    ensure!(
        body.bytes.is_empty() && v["GameState"].is_object(),
        "invalid profile"
    );
    Ok(v)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_complete_checkpoints_and_rejects_torn_writes() {
        for (version, padding) in [(17u32, 18usize), (18, 22)] {
            let lua=b"\x01T\x00\x00\x00\x00\x01\x00\x00\x00S\x09\x00\x00\x00GameStateT\x00\x00\x00\x00\x00\x00\x00\x00";
            let packed = lz4_flex::block::compress(lua);
            let mut data = b"SGB1\0\0\0\0".to_vec();
            data.extend(version.to_le_bytes());
            data.extend(vec![0; 8 + 4 + padding + 4 + 4 + 4]);
            data.extend((packed.len() as u32).to_le_bytes());
            data.extend(packed);
            let checksum = adler2::adler32_slice(&data[8..]);
            data[4..8].copy_from_slice(&checksum.to_le_bytes());
            assert!(decode(&data).unwrap()["GameState"].is_object());
            data.pop();
            assert!(decode(&data).is_err());
        }
    }
    #[test]
    fn rejects_incomplete() {
        for n in 0..32 {
            assert!(decode(&b"SGB1____________________________"[..n]).is_err());
        }
    }
    #[test]
    fn checks_limits_and_types() {
        assert!(
            Reader::new(b"T\xff\xff\xff\xff0000")
                .lua(0, Field::Root)
                .is_err()
        );
        assert_eq!(Reader::new(b"0").lua(0, Field::Root).unwrap(), false);
        assert!(Reader::new(b"1").lua(96, Field::Root).is_err());
    }
}
