use crate::Identifier;
use crate::abi::{BiomeSpec, BlockPos, DimensionSpec, Handle, StructureSpec, StructureStart};
use crate::spec::{CreatureKind, WorldgenSpec};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum WorldgenRequest
{
    RegisterWorldgen
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: WorldgenSpec,
    },

    RegisterGenerator
    {
        dimension: Identifier, handler: Handle
    },

    RegisterBiome
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: BiomeSpec,
    },

    RegisterDimension
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: DimensionSpec,
    },

    RegisterTerrain
    {
        dimension: Identifier, handler: Handle
    },

    RegisterBiomeSource
    {
        dimension: Identifier, biomes: Vec<Identifier>, handler: Handle
    },

    WorldSeed
    {
        world: i32
    },

    Colorizer
    {
        foliage: bool, temperature: f64, rainfall: f64
    },

    DimensionHeight
    {
        dimension: Identifier, height: i32, build_limit: i32
    },

    RegisterSpawns
    {
        dimension: Identifier, handler: Handle
    },

    RegisterStructure
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: StructureSpec,
        finder: Option<Handle>,
    },

    AddStructure
    {
        world: i32, start: StructureStart
    },

    FindStructures
    {
        world: i32, min: [i32; 3], max: [i32; 3], structure: Option<Identifier>
    },

    LocateStructure
    {
        world: i32, structure: Identifier, from: BlockPos, radius: i32
    },

    DimensionSeed
    {
        dimension: Identifier, seed: i64
    },

    SetBiome
    {
        world: i32, x: i32, z: i32, biome: Identifier
    },

    BiomeAt
    {
        world: i32, x: i32, z: i32
    },

    RegisterFeature
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::FeatureSpec,
        handler: Option<Handle>,
    },

    PlaceFeature
    {
        feature: Identifier, world: i32, pos: BlockPos, seed: i64
    },

    /// in run order
    Features,

    BiomeSpawns
    {
        biome: Identifier, kind: CreatureKind
    },

    RegisterTemplate
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::StructureTemplateSpec,
    },

    PlaceTemplate
    {
        world: i32, template: Identifier, origin: BlockPos, rotation: i32, seed: i64
    },
}
