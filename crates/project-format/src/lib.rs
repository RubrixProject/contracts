//! Editable records and operations for every authoring front end.
//! IDs have decimal string representations even in JSON values, preserving all 64 bits.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION: u32 = 0;
pub const MAX_RECORDS: usize = 250_000;
pub type Point = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct Id(pub u64);
impl TryFrom<String> for Id {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        match s.parse::<u64>() {
            Ok(n) if n != 0 && n.to_string() == s => Ok(Self(n)),
            _ => Err(format!("expected a nonzero decimal id, got {s:?}")),
        }
    }
}
impl From<Id> for String {
    fn from(id: Id) -> String {
        id.0.to_string()
    }
}
impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Block,
    Wedge,
    Ball,
    Cylinder,
    Capsule,
    Cone,
    Plane,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Transform {
    pub position: Point,
    pub rotation: Point,
    pub scale: Point,
}
impl Default for Transform {
    fn default() -> Self {
        Self { position: [0.; 3], rotation: [0.; 3], scale: [1.; 3] }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Move {
    pub position: Option<Point>,
    pub rotation: Option<Point>,
    pub scale: Option<Point>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Environment {
    pub direction: Point,
    pub sun: Point,
    pub zenith: Point,
    pub horizon: Point,
    pub ground: Point,
    pub fog: f32,
    pub exposure: f32,
}
impl Default for Environment {
    fn default() -> Self {
        Self {
            direction: [0.45, 0.75, 0.3],
            sun: [0.95, 0.86, 0.72],
            zenith: [0.1, 0.2, 0.42],
            horizon: [0.42, 0.53, 0.66],
            ground: [0.1, 0.09, 0.07],
            fog: 0.0005,
            exposure: 1.,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Visual {
    pub shape: Shape,
    pub colour: String,
    pub mesh: Option<Id>,
    pub material: Option<Id>,
}
impl Default for Visual {
    fn default() -> Self {
        Self { shape: Shape::Block, colour: "#ffffff".into(), mesh: None, material: None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Body {
    pub shape: Shape,
    pub offset: Point,
    pub size: Point,
    pub friction: f32,
    pub bounce: f32,
}
impl Default for Body {
    fn default() -> Self {
        Self { shape: Shape::Block, offset: [0.; 3], size: [1.; 3], friction: 0.6, bounce: 0. }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lamp {
    pub light: Point,
    pub reach: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    pub target: Point,
    pub fov: f32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Paint {
    pub colour: String,
    pub roughness: f32,
    pub metal: f32,
    pub glow: Point,
    pub texture: Option<Id>,
}
impl Default for Paint {
    fn default() -> Self {
        Self { colour: "#ffffff".into(), roughness: 0.7, metal: 0., glow: [0.; 3], texture: None }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Parts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visual: Option<Visual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lamp: Option<Lamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Override {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform: Option<Move>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visual: Option<Visual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lamp: Option<Lamp>,
    pub hidden: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum Property {
    Number(f64),
    Text(String),
    Flag(bool),
    Point(Point),
    Link { link: Id },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub name: String,
    pub scene: Id,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<Id>,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default)]
    pub parts: Parts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefab: Option<Id>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<Id, Override>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub properties: BTreeMap<String, Property>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub source: String,
    pub hash: String,
    pub dependencies: BTreeMap<String, String>,
    pub bytes: u64,
    pub triangles: u64,
    pub textures: u32,
    pub width: u32,
    pub height: u32,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Record {
    Scene {
        name: String,
        #[serde(default)]
        environment: Environment,
        #[serde(default)]
        spawn: Point,
        #[serde(default)]
        module: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        argument: Option<String>,
    },
    Prefab {
        name: String,
    },
    Object(Box<Node>),
    Material {
        name: String,
        paint: Paint,
    },
    Asset {
        name: String,
        asset: Asset,
    },
}
impl Record {
    pub fn name(&self) -> &str {
        match self {
            Self::Scene { name, .. }
            | Self::Prefab { name }
            | Self::Material { name, .. }
            | Self::Asset { name, .. } => name,
            Self::Object(n) => &n.name,
        }
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Scene { .. } => "scene",
            Self::Prefab { .. } => "prefab",
            Self::Material { .. } => "material",
            Self::Asset { .. } => "asset",
            Self::Object(_) => "object",
        }
    }
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub version: u32,
    pub name: String,
    pub next: Id,
    #[serde(deserialize_with = "unique_records")]
    pub records: BTreeMap<Id, Record>,
}
fn unique_records<'de, D: serde::Deserializer<'de>>(d: D) -> Result<BTreeMap<Id, Record>, D::Error> {
    struct Unique;
    impl<'de> serde::de::Visitor<'de> for Unique {
        type Value = BTreeMap<Id, Record>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a map of distinct ids")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((id, item)) = map.next_entry()? {
                if out.len() >= MAX_RECORDS {
                    return Err(serde::de::Error::custom("project record limit"));
                }
                if out.insert(id, item).is_some() {
                    return Err(serde::de::Error::custom(format!("duplicate id {id}")));
                }
            }
            Ok(out)
        }
    }
    d.deserialize_map(Unique)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Visual,
    Body,
    Lamp,
    Camera,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    /// Add a scene. IDs are decimal strings, or omit id to allocate one.
    Scene { id: Option<Id>, name: String },
    /// Add a reusable hierarchy. Use its ID as scene for its children.
    Prefab { id: Option<Id>, name: String },
    /// Copy an object subtree into a new prefab, relative to its root.
    Capture { id: Option<Id>, name: String, source: Id },
    /// Add an object or an empty group. Rotation is in XYZ degrees.
    Create {
        id: Option<Id>,
        name: String,
        scene: Id,
        parent: Option<Id>,
        #[serde(default)]
        transform: Transform,
        #[serde(default)]
        parts: Parts,
        prefab: Option<Id>,
    },
    /// Add many identical objects or prefab instances spaced on a 3D grid.
    Grid {
        name: String,
        scene: Id,
        parent: Option<Id>,
        #[serde(default)]
        transform: Transform,
        #[serde(default)]
        parts: Parts,
        prefab: Option<Id>,
        counts: [u32; 3],
        step: Point,
    },
    /// Reference an existing prefab. Editing its template updates all instances.
    Instantiate {
        id: Option<Id>,
        name: String,
        scene: Id,
        parent: Option<Id>,
        prefab: Id,
        #[serde(default)]
        transform: Transform,
    },
    /// Replace the selected template child's overrides or omit values to clear them.
    Override { id: Id, child: Id, values: Option<Override> },
    /// Duplicate a subtree and remap internal links.
    Duplicate { source: Id, id: Option<Id>, name: String, offset: Option<Point> },
    /// Group siblings without changing their world transforms.
    Group { id: Option<Id>, name: String, ids: Vec<Id> },
    /// Remove a record or subtree. Dangling references reject the whole transaction.
    Delete { id: Id },
    /// Change a record name.
    Rename { id: Id, name: String },
    /// Reparent an object. Omit parent for the scene root.
    Parent {
        id: Id,
        parent: Option<Id>,
        #[serde(default)]
        keep_world: bool,
    },
    /// Set only supplied position, rotation or scale in local or world space.
    Transform {
        id: Id,
        values: Move,
        #[serde(default)]
        world: bool,
    },
    /// Move a selection by the same local offset.
    Translate { ids: Vec<Id>, offset: Point },
    /// Add or replace supplied mesh, static body, camera and lamp components.
    Set { id: Id, parts: Parts },
    /// Remove one component.
    Remove { id: Id, part: Part },
    /// Set a gameplay property. Omit value to remove. Links use {"link":"42"}.
    Property { id: Id, key: String, value: Option<Property> },
    /// Create a reusable material. Colours are #rrggbb.
    Material { id: Option<Id>, name: String, paint: Paint },
    /// Replace a shared material's settings.
    Paint { id: Id, paint: Paint },
    /// Set sun, sky, fog and exposure.
    Environment { scene: Id, values: Environment },
    /// Set the player start in world metres.
    Spawn { scene: Id, position: Point },
    /// Use a project-local Wasm module. Omit module for the built-in explorer.
    Game { scene: Id, module: Option<String>, argument: Option<String> },
    /// Register project-relative glTF, GLB, PNG or JPEG source and its dependencies.
    Import { id: Option<Id>, name: String, source: String },
    /// Refresh an asset in place after its source changes.
    Reimport { id: Id },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    pub version: u32,
    pub label: String,
    pub edits: Vec<Edit>,
    #[serde(default)]
    pub preview: bool,
    pub expected: Option<String>,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_zero_text() {
        let source = r#"{"version":0,"name":"A","next":"4","records":{"1":{"kind":"scene","name":"One","environment":{"direction":[0.45,0.75,0.3],"sun":[0.95,0.86,0.72],"zenith":[0.1,0.2,0.42],"horizon":[0.42,0.53,0.66],"ground":[0.1,0.09,0.07],"fog":0.0005,"exposure":1.0},"spawn":[0.0,0.0,0.0],"module":null},"3":{"kind":"prefab","name":"Tree"}}}"#;
        let p: Project = serde_json::from_str(source).expect("read");
        assert_eq!(serde_json::to_string(&p).expect("write"), source);
        assert!(serde_json::from_str::<Project>(&source.replace("\"3\":", "\"1\":")).is_err());
        assert!(serde_json::from_str::<Edit>(r#"{"op":"delete","id":"0"}"#).is_err());
        assert!(serde_json::from_str::<Edit>(r#"{"op":"delete","id":"1","extra":1}"#).is_err());
    }
}
