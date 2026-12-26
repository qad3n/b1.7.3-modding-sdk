use super::{BlockPos, Handle};
use crate::Identifier;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct SpawnEntry
{
    pub entity: Identifier,
    pub weight: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct StructureSpec
{
    pub name: String,
    pub dimension: Identifier,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct StructurePiece
{
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub label: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct StructureStart
{
    pub structure: Identifier,
    pub origin: BlockPos,
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub pieces: Vec<StructurePiece>,
}

/// generated false means not built yet
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Located
{
    pub x: i32,
    pub z: i32,
    pub generated: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct BiomeSpec
{
    pub name: String,
    pub color: u32,
    pub temperature: f32,
    pub rainfall: f32,
    pub top_block: Option<Identifier>,
    pub filler_block: Option<Identifier>,
    pub weight: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct DimensionSpec
{
    pub name: String,
    pub sky_color: u32,
    pub fog_color: u32,
    pub has_sky: bool,
    pub fill_block: Option<Identifier>,
    pub ground_height: i32,
    pub portal_block: Option<Identifier>,
    pub portal_frame: Option<Identifier>,
    pub biome: Option<Identifier>,
    pub generator: Option<Handle>,
    /// false makes beds explode
    pub beds: bool,
    pub music: Option<MusicSpec>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct MusicSpec
{
    /// numbered files share one pool name
    pub sound: String,
    pub delay: [i32; 2],
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct FeatureInfo
{
    pub id: Identifier,
    pub owner: String,
    pub spec: crate::spec::FeatureSpec,
    pub enabled: bool,
}
