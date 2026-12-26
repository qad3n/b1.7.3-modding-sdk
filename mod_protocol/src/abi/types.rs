use crate::Identifier;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct BlockPos
{
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos
{
    pub const fn new(x: i32, y: i32, z: i32) -> BlockPos { BlockPos { x, y, z } }

    pub fn offset(self, dx: i32, dy: i32, dz: i32) -> BlockPos { BlockPos::new(self.x + dx, self.y + dy, self.z + dz) }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct StackData
{
    pub id: i32,
    pub count: i32,
    pub damage: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct EntityInfo
{
    pub id: i32,
    pub world: i32,
    pub kind: Option<Identifier>,
    pub pos: [f64; 3],
    pub motion: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub health: Option<i32>,
    pub player: Option<String>,
    pub alive: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct BlockCtx
{
    pub world: i32,
    pub pos: BlockPos,
    pub block: i32,
    pub meta: i32,
    pub authority: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Permission
{
    Anyone,
    Op,
    Console,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Target
{
    Server,
    Player(i32),
    All,
    Dimension(i32),
    Tracking(i32, BlockPos),
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogLevel
{
    Info,
    Warn,
    Error,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Sender
{
    pub player: Option<i32>,
    pub name: String,
    pub world: i32,
    pub op: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ChunkInfo
{
    pub world: i32,
    pub x: i32,
    pub z: i32,
    pub seed: i64,
}

/// thousandths of a bucket
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct FluidStack
{
    pub fluid: Identifier,
    pub amount: i32,
}

/// level 0 is a source
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct FluidBlock
{
    pub fluid: Identifier,
    pub level: i32,
    pub source: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ItemInfo
{
    pub max_stack: i32,
    pub max_damage: i32,
    pub subtypes: bool,
    pub block: bool,
    pub cube: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Holder
{
    Tile
    {
        world: i32, pos: BlockPos
    },

    Chunk
    {
        world: i32, x: i32, z: i32
    },

    Entity
    {
        world: i32, id: i32
    },

    /// one value shared by every dimension
    World,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AttachmentChange
{
    pub holder: Holder,
    pub name: crate::Identifier,
    pub data: Option<Vec<u8>>,
}

pub fn attachmentEvent(name: &crate::Identifier) -> crate::Identifier
{
    crate::Identifier::new("loader", &format!("attached/{}/{}", name.namespace(), name.path()))
        .expect("a valid identifier stays valid under a prefix")
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StackRef
{
    Held
    {
        player: i32
    },

    Inventory
    {
        player: i32, slot: i32
    },

    Tile
    {
        world: i32, pos: BlockPos, slot: i32
    },

    /// only during a stack call
    Hooked,

    Cursor
    {
        player: i32
    },

    Entity
    {
        world: i32, id: i32, slot: i32
    },

    Item
    {
        world: i32, id: i32
    },

    Grid
    {
        player: i32, slot: i32
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct WholeStack
{
    pub item: Identifier,
    pub count: i32,
    pub damage: i32,
    pub components: std::collections::BTreeMap<String, Vec<u8>>,
}

/// vanilla blocks report metadata as `meta`
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct StateData
{
    pub block: Identifier,
    pub properties: std::collections::BTreeMap<String, String>,
}

impl StateData
{
    pub fn of(block: Identifier) -> StateData { StateData { block, properties: std::collections::BTreeMap::new() } }

    pub fn with(mut self, property: &str, value: impl ToString) -> StateData
    {
        self.properties.insert(property.to_owned(), value.to_string());
        self
    }

    pub fn get(&self, property: &str) -> Option<&str> { self.properties.get(property).map(String::as_str) }

    pub fn flag(&self, property: &str) -> bool { self.get(property) == Some("true") }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct RayHit
{
    pub pos: BlockPos,
    pub face: i32,
    pub point: [f64; 3],
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct BlockInfo
{
    pub opacity: i32,
    pub light: i32,
    pub hardness: f32,
    pub opaque: bool,
    pub solid: bool,
    pub liquid: bool,
    pub replaceable: bool,
}
