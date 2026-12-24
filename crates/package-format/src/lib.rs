//! Signed distribution records. See docs/packages.md and tests/fixture.rs.
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const HEADER: usize = 108;
pub const LIMIT: usize = HEADER + (512 << 10);
pub const MAGIC: &[u8; 8] = b"RBIX\0\0\0\0";
pub const COVER: usize = 960 * 540 * 3;
pub const CURRENT: (u16, [u16; 2], u16) = (1, [0, 4], 0);

/// A name safe as a single path component on every supported file system.
pub fn digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}
pub fn hash(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Blob(pub String, pub u32);
impl Blob {
    pub fn of(data: &[u8]) -> Self {
        Self(hash(data), data.len() as u32)
    }
    pub fn check(&self, data: &[u8]) -> Result<(), String> {
        if self.1 as usize != data.len() || hash(data) != self.0 {
            return Err(format!("Damaged content {}. Get a fresh copy.", self.0));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Game {
    #[serde(rename = "1")]
    pub slug: String,
    #[serde(rename = "2")]
    pub version: u32,
    #[serde(rename = "3")]
    pub title: String,
    #[serde(rename = "4")]
    pub creator: String,
    #[serde(rename = "5")]
    pub description: String,
    #[serde(rename = "6")]
    pub engine: u16,
    #[serde(rename = "7")]
    pub interface: [u16; 2],
    #[serde(rename = "8")]
    pub wire: u16,
    #[serde(rename = "9")]
    pub seed: u64,
    #[serde(rename = "10")]
    pub argument: String,
    #[serde(rename = "11")]
    pub files: Vec<Blob>,
}
impl Game {
    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|b| u64::from(b.1)).sum()
    }
    fn check(&self) -> Result<(), String> {
        if self.slug.is_empty()
            || self.slug.len() > 64
            || !self.slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err("Use 1–64 lowercase letters, digits or hyphens for the game ID.".into());
        }
        if self.version == 0 {
            return Err("Start at release 1.".into());
        }
        for (name, s, limit, required) in [
            ("title", &self.title, 100, true),
            ("creator", &self.creator, 80, true),
            ("description", &self.description, 1000, false),
            ("argument", &self.argument, 4096, false),
        ] {
            if (required && s.trim().is_empty())
                || s.len() > limit
                || s.chars().any(|c| {
                    c.is_control() || matches!(c,'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{200e}'|'\u{200f}')
                })
            {
                return Err(format!("Invalid {name}. Use one line up to {limit} bytes."));
            }
        }
        let mut names = BTreeSet::new();
        if !(3..=4099).contains(&self.files.len())
            || self.files.iter().any(|Blob(s, n)| !digest(s) || *n == 0 || !names.insert(s))
        {
            return Err("Missing, duplicate or invalid content name or length.".into());
        }
        let last = self.files.len() - 1;
        if !(8..=32 << 20).contains(&self.files[0].1)
            || self.files[1].1 < 8
            || self.files[last].1 as usize != COVER
            || self.bytes() - u64::from(self.files[0].1) - COVER as u64 > 256 << 20
        {
            return Err("Module, scene or cover size is outside the package limits.".into());
        }
        Ok(())
    }
    /// Exact input to Ed25519. Insert the signature at offset 44.
    pub fn message(&self, key: &[u8]) -> Result<Vec<u8>, String> {
        self.check()?;
        let body = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if body.len() > LIMIT - HEADER || key.len() != 32 {
            return Err("Invalid manifest size or key.".into());
        }
        Ok([MAGIC.as_slice(), &(body.len() as u32).to_le_bytes(), key, &body].concat())
    }
    pub fn check_kind(index: usize, data: &[u8]) -> Result<(), String> {
        match index {
            0 if !data.starts_with(b"\0asm\x01\0\0\0") => Err("Expected portable WebAssembly.".into()),
            1 if !data.starts_with(b"LEVEL\0\0\0") => Err("Expected a cooked level v0.".into()),
            _ => Ok(()),
        }
    }
}

/// Read only twelve bytes before deciding how much metadata to request.
pub fn length(first: &[u8]) -> Result<usize, String> {
    if !first.starts_with(MAGIC) {
        return Err("This is not a Rubrix v0 package. Check the file or update Launcher.".into());
    }
    let n = u32::from_le_bytes(first.get(8..12).and_then(|b| b.try_into().ok()).ok_or("Incomplete package header.")?)
        as usize;
    if !(1..=LIMIT - HEADER).contains(&n) {
        return Err("Manifest too large or empty.".into());
    }
    Ok(HEADER + n)
}
#[derive(Clone, Debug)]
pub struct Release {
    pub game: Game,
    pub signer: String,
    pub id: String,
    pub bytes: Vec<u8>,
}
impl Release {
    /// Accept exactly one signed list, without payload bytes.
    pub fn parse(raw: &[u8]) -> Result<Self, String> {
        if length(raw)? != raw.len() {
            return Err("Incomplete manifest or unexpected trailing bytes.".into());
        }
        let key = &raw[12..44];
        let body = &raw[HEADER..];
        let msg = [&raw[..44], body].concat();
        UnparsedPublicKey::new(&ED25519, key)
            .verify(&msg, &raw[44..HEADER])
            .map_err(|_| "Invalid signature. Ask the creator for an intact copy.")?;
        let game: Game = serde_json::from_slice(body).map_err(|e| format!("Invalid game information: {e}"))?;
        if game.message(key)? != msg {
            return Err("Noncanonical manifest.".into());
        }
        let id = hash(&[key, game.slug.as_bytes()].concat());
        Ok(Self { game, signer: hash(key), id, bytes: raw.to_vec() })
    }
    pub fn total(&self) -> u64 {
        self.bytes.len() as u64 + self.game.bytes()
    }
}
