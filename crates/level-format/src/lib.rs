//! Cooked static scenery version zero. No rendering, physics or file access.
//! The field order is part of the local build format. See docs/projects.md.
use serde::{Deserialize, Serialize};

pub const MAGIC: &[u8; 8] = b"LEVEL\0\0\0";
pub const MAX_BYTES: usize = 256 << 20;
pub const MAX_ITEMS: usize = 1_000_000;
pub type Point = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    Block,
    Wedge,
    Ball,
    Cylinder,
    Capsule,
    Cone,
    Plane,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub at: Point,
    pub rotation: [f32; 4],
    pub scale: Point,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Draw {
    pub object: u64,
    pub instance: u64,
    pub pose: Pose,
    pub form: Form,
    /// Zero uses the built-in form.
    pub mesh: u64,
    /// Zero uses the model's own materials or plain white.
    pub material: u64,
    pub colour: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Solid {
    pub pose: Pose,
    pub form: Form,
    pub friction: f32,
    pub bounce: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paint {
    pub id: u64,
    pub colour: u32,
    pub roughness: f32,
    pub metal: f32,
    pub glow: Point,
    pub texture: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lamp {
    pub at: Point,
    pub light: Point,
    pub reach: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub id: u64,
    pub eye: Point,
    pub target: Point,
    pub fov: f32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub id: u64,
    pub data: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub direction: Point,
    pub sun: Point,
    pub zenith: Point,
    pub horizon: Point,
    pub ground: Point,
    pub fog: f32,
    pub exposure: f32,
    pub cameras: Vec<Camera>,
    pub lamps: Vec<Lamp>,
    pub materials: Vec<Paint>,
    pub objects: Vec<Draw>,
    pub solids: Vec<Solid>,
    pub assets: Vec<Asset>,
}
fn light(v: Point) -> bool {
    v.into_iter().all(|n| (0.0..=100000.).contains(&n))
}
fn point(v: Point) -> bool {
    v.into_iter().all(|n| n.abs() <= 1_000_000.)
}
impl Pose {
    pub fn valid(&self) -> bool {
        point(self.at)
            && self.scale.iter().all(|n| (0.0001..=100_000.).contains(n))
            && (self.rotation.iter().map(|n| n * n).sum::<f32>() - 1.).abs() < 0.001
    }
}
impl Level {
    /// Check bounds before either engine subsystem uses a placement.
    pub fn check(&self) -> Result<(), String> {
        if self.objects.len() > MAX_ITEMS
            || self.solids.len() > MAX_ITEMS
            || self.materials.len() > 65534
            || self.assets.len() > 4096
            || self.lamps.len() > 65536
            || self.cameras.len() > 4096
        {
            return Err("level exceeds scene limits".into());
        }
        if !point(self.direction)
            || ![self.sun, self.zenith, self.horizon, self.ground].into_iter().all(light)
            || !(0.0..=10.).contains(&self.fog)
            || !(0.001..=1000.).contains(&self.exposure)
        {
            return Err("invalid environment".into());
        }
        if self.objects.iter().any(|o| !o.pose.valid() || o.object == 0 || o.colour > 0xffffff) {
            return Err("invalid visual placement".into());
        }
        if self.solids.iter().any(|s| {
            !s.pose.valid()
                || s.pose.at.iter().any(|n| n.abs() > 16000.)
                || s.form == Form::Plane
                || !(0.0..=1.).contains(&s.friction)
                || !(0.0..=1.).contains(&s.bounce)
        }) {
            return Err("invalid static collider".into());
        }
        if self
            .cameras
            .iter()
            .any(|c| !point(c.eye) || !point(c.target) || c.eye == c.target || !(5.0..=150.).contains(&c.fov))
        {
            return Err("invalid camera".into());
        }
        if self.lamps.iter().any(|l| !point(l.at) || !light(l.light) || !(0.001..=100000.).contains(&l.reach)) {
            return Err("invalid lamp".into());
        }
        if self.materials.iter().any(|m| {
            !light(m.glow)
                || m.colour > 0xffffff
                || !(0.0..=1.).contains(&m.roughness)
                || !(0.0..=1.).contains(&m.metal)
        }) {
            return Err("invalid material".into());
        }
        Ok(())
    }
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        self.check()?;
        let mut bytes = MAGIC.to_vec();
        bytes.extend(postcard::to_allocvec(self).map_err(|e| e.to_string())?);
        if bytes.len() > MAX_BYTES {
            return Err("level exceeds 256 MiB".into());
        }
        Ok(bytes)
    }
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_BYTES {
            return Err("level exceeds 256 MiB".into());
        }
        let raw = bytes.strip_prefix(MAGIC).ok_or("unsupported level version")?;
        let (level, left) = postcard::take_from_bytes::<Self>(raw).map_err(|e| format!("broken level: {e}"))?;
        if !left.is_empty() {
            return Err("trailing bytes in level".into());
        }
        level.check()?;
        Ok(level)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_layout_and_bad_lengths() {
        let mut bytes = b"LEVEL\0\0\0".to_vec();
        bytes.extend([0; 64]);
        bytes.extend(1f32.to_le_bytes());
        bytes.extend([0; 6]);
        let level = Level::read(&bytes).expect("empty scene");
        assert_eq!(level.bytes().expect("encode"), bytes);
        for n in 0..bytes.len() {
            assert!(Level::read(&bytes[..n]).is_err());
        }
        bytes[7] = 1;
        assert!(Level::read(&bytes).is_err());
    }
}
