use crate::rt::call;
use crate::terrain::ChunkBlocks;
use crate::{Result, dispatch, expectUnit, ownIdentifier};
use mod_protocol::Identifier;
use mod_protocol::abi::{
    BiomeSpec, BlockPos, ChunkInfo, DimensionSpec, RegistryKind, SpawnEntry, StructureSpec, WorldgenRequest,
};
use mod_protocol::spec::{CreatureKind, WorldgenKind, WorldgenSpec};
use std::rc::Rc;

pub struct Worldgen;

impl Worldgen
{
    pub fn ore(&self, name: &str, block: &str, veinSize: i32, perChunk: i32, y: [i32; 2]) -> Result<()>
    {
        let spec: WorldgenSpec = WorldgenSpec {
            kind: WorldgenKind::Ore,
            block: ownIdentifier(block)?,
            dimension: Identifier::minecraft("overworld"),
            vein_size: veinSize,
            per_chunk: perChunk,
            y,
            replaces: None,
            biomes: Vec::new(),
        };
        expectUnit(call(WorldgenRequest::RegisterWorldgen { name: name.to_owned(), spec }))
    }

    pub fn feature(&self, name: &str, spec: WorldgenSpec) -> Result<()>
    {
        expectUnit(call(WorldgenRequest::RegisterWorldgen { name: name.to_owned(), spec }))
    }

    pub fn add(&self, name: &str, feature: crate::FeatureBuilder) -> Result<()>
    {
        crate::features::register(name, feature, None)
    }

    pub fn custom(
        &self,
        name: &str,
        feature: crate::FeatureBuilder,
        handler: impl Fn(&crate::FeatureCtx) -> bool + 'static,
    ) -> Result<()>
    {
        crate::features::register(name, feature, Some(Rc::new(handler)))
    }
}

pub struct Dimensions;

impl Dimensions
{
    pub fn register(&self, name: &str, spec: DimensionSpec) -> Result<Dimension>
    {
        expectUnit(call(WorldgenRequest::RegisterDimension { name: name.to_owned(), spec }))?;
        Ok(Dimension { m_id: ownIdentifier(name)? })
    }

    pub fn biome(&self, name: &str, spec: BiomeSpec) -> Result<()>
    {
        expectUnit(call(WorldgenRequest::RegisterBiome { name: name.to_owned(), spec }))
    }

    pub fn generator(&self, dimension: &str, handler: impl Fn(ChunkInfo) + 'static) -> Result<()>
    {
        addGenerator(ownIdentifier(dimension)?, handler)
    }

    pub fn biomeSource(
        &self,
        dimension: &str,
        biomes: &[&str],
        handler: impl Fn(&ChunkInfo) -> crate::ChunkBiomes + 'static,
    ) -> Result<()>
    {
        addBiomeSource(ownIdentifier(dimension)?, biomes, handler)
    }

    pub fn terrain(&self, dimension: &str, handler: impl Fn(&ChunkInfo, &mut ChunkBlocks) + 'static) -> Result<()>
    {
        addTerrain(ownIdentifier(dimension)?, handler)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Dimension
{
    m_id: Identifier,
}

impl Dimension
{
    pub fn id(&self) -> &Identifier { &self.m_id }

    /// known once registration ends
    pub fn numeric(&self) -> Option<i32> { crate::resolve(RegistryKind::Dimension, &self.m_id).ok() }

    /// fills 128 high before the generators
    pub fn terrain(&self, handler: impl Fn(&ChunkInfo, &mut ChunkBlocks) + 'static) -> Result<&Self>
    {
        addTerrain(self.m_id.clone(), handler)?;
        Ok(self)
    }

    pub fn generator(&self, handler: impl Fn(ChunkInfo) + 'static) -> Result<&Self>
    {
        addGenerator(self.m_id.clone(), handler)?;
        Ok(self)
    }

    pub fn biomeSource(
        &self,
        biomes: &[&str],
        handler: impl Fn(&ChunkInfo) -> crate::ChunkBiomes + 'static,
    ) -> Result<&Self>
    {
        addBiomeSource(self.m_id.clone(), biomes, handler)?;
        Ok(self)
    }

    /// multiples of 16 up to 256
    pub fn height(&self, height: i32, buildLimit: i32) -> Result<&Self>
    {
        expectUnit(call(WorldgenRequest::DimensionHeight {
            dimension: self.m_id.clone(),
            height,
            build_limit: buildLimit,
        }))?;
        Ok(self)
    }

    /// replaces the save seed
    pub fn seed(&self, seed: i64) -> Result<&Self>
    {
        expectUnit(call(WorldgenRequest::DimensionSeed { dimension: self.m_id.clone(), seed }))?;
        Ok(self)
    }

    /// an absent list keeps the biome list
    pub fn spawns(&self, handler: impl Fn(&SpawnQuery) -> Option<Vec<SpawnEntry>> + 'static) -> Result<&Self>
    {
        let handle: u32 = dispatch::addSpawnList(Rc::new(handler));
        expectUnit(call(WorldgenRequest::RegisterSpawns { dimension: self.m_id.clone(), handler: handle }))?;
        Ok(self)
    }
}

pub struct Structures;

impl Structures
{
    pub fn template(&self, name: &str, spec: mod_protocol::spec::StructureTemplateSpec) -> Result<()>
    {
        crate::expectUnit(crate::rt::call(mod_protocol::abi::WorldgenRequest::RegisterTemplate {
            name: crate::ownIdentifier(name)?.to_string(),
            spec,
        }))
    }

    pub fn register(&self, name: &str, label: &str, dimension: &str) -> Result<Structure>
    {
        addStructure(name, label, dimension, None)
    }

    /// lets locate find unbuilt ones
    pub fn withFinder(
        &self,
        name: &str,
        label: &str,
        dimension: &str,
        finder: impl Fn(i64, i32, i32) -> bool + 'static,
    ) -> Result<Structure>
    {
        addStructure(name, label, dimension, Some(dispatch::addFinder(Rc::new(finder))))
    }
}

fn addStructure(name: &str, label: &str, dimension: &str, finder: Option<u32>) -> Result<Structure>
{
    let spec: StructureSpec = StructureSpec { name: label.to_owned(), dimension: ownIdentifier(dimension)? };
    expectUnit(call(WorldgenRequest::RegisterStructure { name: name.to_owned(), spec, finder }))?;
    Ok(Structure { m_id: ownIdentifier(name)? })
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Structure
{
    m_id: Identifier,
}

impl Structure
{
    pub fn id(&self) -> &Identifier { &self.m_id }
}

#[derive(Clone, Copy, Debug)]
pub struct SpawnQuery
{
    pub world: crate::world::World,
    pub kind: CreatureKind,
    pub pos: BlockPos,
}

pub fn spawnEntry(entity: &str, weight: i32) -> Result<SpawnEntry>
{
    Ok(SpawnEntry { entity: ownIdentifier(entity)?, weight })
}

fn addGenerator(dimension: Identifier, handler: impl Fn(ChunkInfo) + 'static) -> Result<()>
{
    let handle: u32 = dispatch::addGenerator(Rc::new(handler));
    expectUnit(call(WorldgenRequest::RegisterGenerator { dimension, handler: handle }))
}

fn addTerrain(dimension: Identifier, handler: impl Fn(&ChunkInfo, &mut ChunkBlocks) + 'static) -> Result<()>
{
    let handle: u32 = dispatch::addTerrain(Rc::new(handler));
    expectUnit(call(WorldgenRequest::RegisterTerrain { dimension, handler: handle }))
}

fn addBiomeSource(
    dimension: Identifier,
    biomes: &[&str],
    handler: impl Fn(&ChunkInfo) -> crate::ChunkBiomes + 'static,
) -> Result<()>
{
    let biomes: Vec<Identifier> = biomes.iter().map(|name| ownIdentifier(name)).collect::<Result<_>>()?;
    let handle: u32 = dispatch::addBiomeSource(Rc::new(handler));
    expectUnit(call(WorldgenRequest::RegisterBiomeSource { dimension, biomes, handler: handle }))
}
