use crate::rt::{call, fire};
use crate::terrain::structure::StructureBox;
use crate::{
    Error, ItemStack, Result, expectBool, expectDemand, expectEntities, expectEntity, expectFluid, expectFluidBlock,
    expectId, expectInt, expectLocated, expectLong, expectStack, expectStarts, expectText, expectUnit, fetchData,
};
use mod_protocol::Identifier;
use mod_protocol::abi::{
    BlockInfo, BlockPos, EnergyDemand, EnergyLevel, EntityInfo, EntityRequest, FluidBlock, FluidStack, HostReply,
    InventoryRequest, Located, LootView, MachineView, MetaRequest, PlayerRequest, RayHit, RecipeView, RegistryRequest,
    ScreenRequest, SharedRequest, StackData, StackRef, StateData, StoredRequest, StructureStart, TankLevel,
    ViewerRequest, WholeStack, WorldRequest, WorldgenRequest,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::rc::Rc;

mod blast;
mod block;
mod entity;
mod player;
mod rules;

pub use block::BlockCtx;
pub use entity::{Entity, EntityUid};
pub use player::{Player, allPlayers, broadcast, displayName, send, setWorldTime};
pub use rules::{gameRule, setGameRule};

pub fn encode<T: Serialize>(value: &T) -> Vec<u8> { mod_protocol::wire::encode(value) }

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> { Ok(mod_protocol::wire::decode(bytes)?) }

pub(crate) fn encodeStored<T: Serialize>(value: &T) -> Vec<u8> { mod_protocol::wire::encodeStored(value) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct World
{
    pub dimension: i32,
}

impl World
{
    pub const OVERWORLD: World = World { dimension: 0 };
    pub const NETHER: World = World { dimension: -1 };

    /// returns the leftover count
    pub fn insertItem(self, pos: BlockPos, face: i32, stack: ItemStack, simulate: bool) -> Result<i32>
    {
        let stack: mod_protocol::abi::StackData = stack.raw()?;
        expectInt(call(InventoryRequest::InsertItem { world: self.dimension, pos, face, stack, simulate }))
    }

    pub fn extractItem(self, pos: BlockPos, face: i32, max: i32, simulate: bool) -> Option<ItemStack>
    {
        expectStack(crate::rt::logged(call(InventoryRequest::ExtractItem {
            world: self.dimension,
            pos,
            face,
            max,
            simulate,
        })))
        .ok()
        .flatten()
        .map(ItemStack::fromRaw)
    }

    pub fn checkLeafDecay(self, pos: BlockPos) -> bool
    {
        expectBool(crate::rt::logged(call(WorldRequest::CheckLeafDecay { world: self.dimension, pos })))
            .unwrap_or(false)
    }

    pub fn extractMatching(
        self,
        pos: BlockPos,
        face: i32,
        filter: crate::ItemFilter,
        max: i32,
        simulate: bool,
    ) -> Option<ItemStack>
    {
        let call: InventoryRequest =
            InventoryRequest::ExtractMatching { world: self.dimension, pos, face, filter, max, simulate };
        expectStack(crate::rt::logged(crate::rt::call(call))).ok().flatten().map(ItemStack::fromRaw)
    }

    pub fn capabilities(self, pos: BlockPos, face: i32) -> i32
    {
        expectInt(call(SharedRequest::Capabilities { world: self.dimension, pos, face })).unwrap_or(0)
    }

    pub fn energyDemand(self, pos: BlockPos, face: i32, kind: &Identifier) -> Option<EnergyDemand>
    {
        expectDemand(call(SharedRequest::EnergyDemand { world: self.dimension, pos, face, kind: kind.clone() }))
    }

    pub fn sendEnergy(self, pos: BlockPos, face: i32, kind: &Identifier, amount: i64, simulate: bool) -> i64
    {
        let request: SharedRequest =
            SharedRequest::SendEnergy { world: self.dimension, pos, face, kind: kind.clone(), amount, simulate };
        expectLong(crate::rt::logged(call(request))).unwrap_or(0)
    }

    pub fn energyLevel(self, pos: BlockPos, face: i32, kind: &Identifier) -> Option<EnergyLevel>
    {
        match call(SharedRequest::EnergyLevel { world: self.dimension, pos, face, kind: kind.clone() })
        {
            HostReply::Energy(level) => level,
            _ => None,
        }
    }

    pub fn takeEnergy(self, pos: BlockPos, face: i32, kind: &Identifier, amount: i64, simulate: bool) -> i64
    {
        let request: SharedRequest =
            SharedRequest::TakeEnergy { world: self.dimension, pos, face, kind: kind.clone(), amount, simulate };
        expectLong(crate::rt::logged(call(request))).unwrap_or(0)
    }

    pub fn setEnergy(self, pos: BlockPos, amount: i64) -> Result<()>
    {
        expectUnit(call(SharedRequest::SetEnergy { world: self.dimension, pos, amount }))
    }

    pub fn tankLevel(self, pos: BlockPos) -> Option<TankLevel>
    {
        match call(SharedRequest::TankLevel { world: self.dimension, pos })
        {
            HostReply::Tank(level) => level,
            _ => None,
        }
    }

    pub fn setTank(self, pos: BlockPos, stack: Option<&FluidStack>) -> Result<()>
    {
        expectUnit(call(SharedRequest::SetTank { world: self.dimension, pos, stack: stack.cloned() }))
    }

    pub fn fillFluid(self, pos: BlockPos, face: i32, stack: &FluidStack, simulate: bool) -> i32
    {
        let request: SharedRequest =
            SharedRequest::FillFluid { world: self.dimension, pos, face, stack: stack.clone(), simulate };
        expectInt(crate::rt::logged(call(request))).unwrap_or(0)
    }

    pub fn drainFluid(self, pos: BlockPos, face: i32, max: i32, simulate: bool) -> Option<FluidStack>
    {
        expectFluid(crate::rt::logged(call(SharedRequest::DrainFluid {
            world: self.dimension,
            pos,
            face,
            max,
            simulate,
        })))
    }

    pub fn fluidAt(self, pos: BlockPos) -> Option<FluidBlock>
    {
        expectFluidBlock(call(WorldRequest::FluidAt { world: self.dimension, pos }))
    }

    pub fn blockDrops(self, pos: BlockPos) -> Vec<ItemStack>
    {
        match call(WorldRequest::BlockDrops { world: self.dimension, pos })
        {
            HostReply::Stacks(stacks) => stacks.into_iter().map(ItemStack::fromRaw).collect(),
            _ => Vec::new(),
        }
    }

    pub fn blockDropStack(self, pos: BlockPos) -> Option<ItemStack>
    {
        match call(WorldRequest::BlockDropStack { world: self.dimension, pos })
        {
            HostReply::Stack(stack) => stack.map(ItemStack::fromRaw),
            _ => None,
        }
    }

    /// never uses up the stack
    pub fn placeBlock(self, pos: BlockPos, face: i32, stack: &ItemStack) -> Result<bool>
    {
        let stack: StackData = stack.raw()?;
        expectBool(call(WorldRequest::PlaceBlock { world: self.dimension, pos, face, stack }))
    }

    pub fn dropItem(self, pos: [f64; 3], stack: &ItemStack, motion: [f64; 3], delay: i32) -> Result<Entity>
    {
        let stack: StackData = stack.raw()?;
        let id: i32 = expectInt(call(EntityRequest::DropItem { world: self.dimension, pos, stack, motion, delay }))?;
        Ok(Entity { world: self, id })
    }

    pub fn inventorySize(self, pos: BlockPos) -> i32
    {
        expectInt(call(InventoryRequest::InventorySize { world: self.dimension, pos })).unwrap_or(0)
    }

    /// needs api 2.7
    pub fn slotAccepts(self, pos: BlockPos, slot: i32, stack: &ItemStack) -> bool
    {
        let Ok(stack) = stack.raw()
        else
        {
            return false;
        };

        expectBool(call(InventoryRequest::SlotAccepts { world: self.dimension, pos, slot, stack })).unwrap_or(false)
    }

    pub fn biomeAt(self, x: i32, z: i32) -> Option<Identifier>
    {
        expectId(call(WorldgenRequest::BiomeAt { world: self.dimension, x, z }))
    }

    pub fn biomeSpawns(biome: &str, kind: crate::CreatureKind) -> Vec<crate::SpawnEntry>
    {
        let Ok(biome) = Identifier::parse(biome)
        else
        {
            return Vec::new();
        };

        match call(WorldgenRequest::BiomeSpawns { biome, kind })
        {
            mod_protocol::abi::HostReply::SpawnEntries(entries) => entries,
            _ => Vec::new(),
        }
    }

    pub fn entitiesIn(self, min: [f64; 3], max: [f64; 3]) -> Vec<EntityInfo>
    {
        expectEntities(call(EntityRequest::EntitiesIn { world: self.dimension, min, max }))
    }

    pub fn block(self, pos: BlockPos) -> i32
    {
        expectInt(call(WorldRequest::GetBlock { world: self.dimension, pos })).unwrap_or(0)
    }

    pub fn height(self, x: i32, z: i32) -> i32
    {
        expectInt(call(WorldRequest::Height { world: self.dimension, x, z })).unwrap_or(0)
    }

    pub fn isAir(self, pos: BlockPos) -> bool { self.block(pos) == 0 }

    pub fn clear(self, pos: BlockPos) -> Result<bool> { self.setBlock(pos, 0, 0) }

    pub fn blockName(self, pos: BlockPos) -> Option<Identifier>
    {
        crate::nameOf(crate::RegistryKind::Block, self.block(pos))
    }

    pub fn is(self, pos: BlockPos, name: &str) -> bool { crate::blockIs(self.block(pos), name) }

    pub fn tagged(self, pos: BlockPos, tag: &str) -> bool { crate::blockTagged(self.block(pos), tag) }

    pub fn place(self, pos: BlockPos, name: &str) -> Result<bool>
    {
        let block: Identifier = Identifier::parseIn(name, &crate::modId())?;
        self.setBlockState(pos, StateData::of(block))
    }

    pub fn entitiesAlong(self, from: [f64; 3], to: [f64; 3], radius: f64, exclude: Option<i32>) -> Vec<EntityInfo>
    {
        expectEntities(call(EntityRequest::EntitiesAlong { world: self.dimension, from, to, radius, exclude }))
    }

    pub fn rayTrace(self, from: [f64; 3], to: [f64; 3], liquids: bool) -> Option<RayHit>
    {
        match call(WorldRequest::RayTrace { world: self.dimension, from, to, liquids })
        {
            HostReply::Hit(hit) => hit,
            _ => None,
        }
    }

    pub fn mapColor(block: i32) -> u32
    {
        expectInt(call(RegistryRequest::BlockMapColor { block })).map_or(0, |color| color as u32)
    }

    pub fn blockInfo(block: i32) -> BlockInfo
    {
        match call(RegistryRequest::BlockInfo { block })
        {
            HostReply::BlockInfo(Some(info)) => info,
            _ => BlockInfo::default(),
        }
    }

    pub fn meta(self, pos: BlockPos) -> i32
    {
        expectInt(call(WorldRequest::GetMeta { world: self.dimension, pos })).unwrap_or(0)
    }

    pub fn setBlock(self, pos: BlockPos, block: impl Into<crate::BlockRef>, meta: i32) -> Result<bool>
    {
        let block: i32 = block.into().id()?;
        expectBool(call(WorldRequest::SetBlock { world: self.dimension, pos, block, meta, notify: true }))
    }

    pub fn placeTemplate(
        self,
        template: impl crate::IntoName,
        origin: BlockPos,
        rotation: i32,
        seed: i64,
    ) -> Result<bool>
    {
        let template: mod_protocol::Identifier = template.intoName()?;
        crate::expectBool(call(WorldgenRequest::PlaceTemplate {
            world: self.dimension,
            template,
            origin,
            rotation,
            seed,
        }))
    }

    pub fn blockEvent(self, pos: BlockPos, kind: i32, data: i32) -> Result<()>
    {
        expectUnit(call(WorldRequest::BlockEvent { world: self.dimension, pos, kind, data }))
    }

    pub fn setBlockQuiet(self, pos: BlockPos, block: impl Into<crate::BlockRef>, meta: i32) -> Result<bool>
    {
        let block: i32 = block.into().id()?;
        expectBool(call(WorldRequest::SetBlock { world: self.dimension, pos, block, meta, notify: false }))
    }

    /// keeps the tile entity
    pub fn swapBlock(self, pos: BlockPos, block: impl Into<crate::BlockRef>, meta: i32) -> Result<bool>
    {
        let block: i32 = block.into().id()?;
        expectBool(call(WorldRequest::SwapBlock { world: self.dimension, pos, block, meta }))
    }

    pub fn setBiome(self, x: i32, z: i32, biome: &str) -> Result<()>
    {
        let biome: Identifier = Identifier::parse(biome).map_err(|error| Error(format!("biome {biome}: {error:?}")))?;
        expectUnit(call(WorldgenRequest::SetBiome { world: self.dimension, x, z, biome }))
    }

    pub fn setWeather(self, raining: bool, thundering: bool, ticks: i32) -> Result<()>
    {
        expectUnit(call(WorldRequest::Weather { world: self.dimension, raining, thundering, ticks }))
    }

    pub fn blockState(self, pos: BlockPos) -> Option<StateData>
    {
        crate::expectState(call(WorldRequest::BlockState { world: self.dimension, pos })).ok().flatten()
    }

    /// reads the epoch cache
    pub fn stateAt(self, pos: BlockPos) -> Option<Rc<StateData>> { crate::stateOf(self.block(pos), self.meta(pos)) }

    /// the same block keeps its tile entity
    pub fn setBlockState(self, pos: BlockPos, state: StateData) -> Result<bool>
    {
        expectBool(call(WorldRequest::SetBlockState { world: self.dimension, pos, state, notify: true }))
    }

    pub fn lightning(self, pos: [f64; 3]) -> Result<()>
    {
        expectUnit(call(WorldRequest::Lightning { world: self.dimension, pos }))
    }

    pub fn dropBlockItems(self, pos: BlockPos, block: impl Into<crate::BlockRef>, meta: i32) -> Result<()>
    {
        let block: i32 = block.into().id()?;
        expectUnit(call(WorldRequest::DropBlockItems { world: self.dimension, pos, block, meta }))
    }

    pub fn breakEffect(self, pos: BlockPos, block: impl Into<crate::BlockRef>, meta: i32) -> Result<()>
    {
        let block: i32 = block.into().id()?;
        expectUnit(call(WorldRequest::BlockEffect { world: self.dimension, pos, block, meta }))
    }

    pub fn setMeta(self, pos: BlockPos, meta: i32) -> Result<()>
    {
        expectUnit(call(WorldRequest::SetMeta { world: self.dimension, pos, meta }))
    }

    pub fn notifyNeighbors(self, pos: BlockPos, block: impl Into<crate::BlockRef>) -> Result<()>
    {
        let block: i32 = block.into().id()?;
        expectUnit(call(WorldRequest::NotifyNeighbors { world: self.dimension, pos, block }))
    }

    pub fn notifyAround(self, pos: BlockPos) -> Result<()> { self.notifyNeighbors(pos, self.block(pos)) }

    pub fn scheduleTick(self, pos: BlockPos, block: impl Into<crate::BlockRef>, delay: i32) -> Result<()>
    {
        let block: i32 = block.into().id()?;
        expectUnit(call(WorldRequest::ScheduleTick { world: self.dimension, pos, block, delay }))
    }

    pub fn markBlockForRender(self, pos: BlockPos) { fire(WorldRequest::MarkForRender { world: self.dimension, pos }); }

    pub fn light(self, pos: BlockPos) -> i32
    {
        expectInt(call(WorldRequest::Light { world: self.dimension, pos })).unwrap_or(0)
    }

    pub fn isPowered(self, pos: BlockPos) -> bool
    {
        expectBool(call(WorldRequest::IsPowered { world: self.dimension, pos })).unwrap_or(false)
    }

    pub fn setSkyTime(self, time: Option<i64>) { fire(WorldRequest::SetSkyTime { world: self.dimension, time }); }

    pub fn time(self) -> i64 { expectLong(call(WorldRequest::WorldTime { world: self.dimension })).unwrap_or(0) }

    /// draws from the world random
    pub fn random(self, bound: i32) -> i32
    {
        expectInt(call(WorldRequest::WorldRandom { world: self.dimension, bound })).unwrap_or(0)
    }

    pub fn chance(self, probability: f64) -> bool
    {
        let resolution: i32 = 1000000;
        (self.random(resolution) as f64) < probability * resolution as f64
    }

    pub fn setSpawner(self, pos: BlockPos, entity: &str) -> Result<()>
    {
        expectUnit(call(WorldRequest::SetSpawner { world: self.dimension, pos, entity: entity.to_owned() }))
    }

    /// nothing for blocks that never tick randomly
    pub fn randomTick(self, pos: BlockPos) -> Result<()>
    {
        expectUnit(call(WorldRequest::RandomTick { world: self.dimension, pos }))
    }

    pub fn fertilize(self, pos: BlockPos) -> Result<()>
    {
        expectUnit(call(WorldRequest::Fertilize { world: self.dimension, pos }))
    }

    pub fn seed(self) -> i64 { expectLong(call(WorldgenRequest::WorldSeed { world: self.dimension })).unwrap_or(0) }

    pub fn addStructure(self, start: StructureStart) -> Result<()>
    {
        expectUnit(call(WorldgenRequest::AddStructure { world: self.dimension, start }))
    }

    /// trims pieces outside the box
    pub fn structures(self, bounds: StructureBox, kind: Option<&Identifier>) -> Result<Vec<StructureStart>>
    {
        let StructureBox { m_min: min, m_max: max } = bounds;

        expectStarts(call(WorldgenRequest::FindStructures {
            world: self.dimension,
            min,
            max,
            structure: kind.cloned(),
        }))
    }

    pub fn structuresAt(self, pos: BlockPos) -> Result<Vec<StructureStart>>
    {
        let at: [i32; 3] = [pos.x, pos.y, pos.z];
        self.structures(StructureBox::new(at, at), None)
    }

    pub fn locate(self, kind: &Identifier, from: BlockPos, radius: i32) -> Result<Option<Located>>
    {
        expectLocated(call(WorldgenRequest::LocateStructure {
            world: self.dimension,
            structure: kind.clone(),
            from,
            radius,
        }))
    }

    pub fn isAuthority(self) -> bool
    {
        expectBool(call(WorldRequest::IsAuthority { world: self.dimension })).unwrap_or(false)
    }

    /// needs api 2.2 from 0 peaceful to 3
    pub fn difficulty(self) -> Result<i32> { expectInt(call(WorldRequest::Difficulty { world: self.dimension })) }

    /// needs api 2.2
    pub fn peaceful(self) -> bool { self.difficulty().is_ok_and(|difficulty| difficulty == 0) }

    /// needs api 2.2
    pub fn hasTile(self, pos: BlockPos) -> bool
    {
        expectBool(call(WorldRequest::HasTile { world: self.dimension, pos })).unwrap_or(false)
    }

    pub fn spawnItem(self, pos: [f64; 3], stack: ItemStack) -> Result<()>
    {
        expectUnit(call(EntityRequest::SpawnItem { world: self.dimension, pos, stack: stack.raw()? }))
    }

    pub fn spawnEntity(self, kind: &str, pos: [f64; 3]) -> Result<Entity>
    {
        let kind: Identifier = Identifier::parse(kind)?;
        let id: i32 =
            expectInt(call(EntityRequest::SpawnEntity { world: self.dimension, kind, pos, data: Vec::new() }))?;
        Ok(Entity { world: self, id })
    }

    pub fn entity(self, id: i32) -> Option<EntityInfo>
    {
        expectEntity(call(EntityRequest::Entity { world: self.dimension, id }))
    }

    pub fn entitiesNear(self, pos: [f64; 3], radius: f64) -> Vec<EntityInfo>
    {
        expectEntities(call(EntityRequest::EntitiesNear { world: self.dimension, pos, radius }))
    }

    pub fn players(self) -> Vec<Player>
    {
        expectEntities(call(PlayerRequest::Players { world: Some(self.dimension) }))
            .into_iter()
            .map(|info| Player { id: info.id })
            .collect()
    }

    pub fn playSound(self, pos: [f64; 3], sound: &str, volume: f32, pitch: f32)
    {
        fire(WorldRequest::PlaySound { world: self.dimension, pos, sound: sound.to_owned(), volume, pitch });
    }

    pub fn particle(self, name: &str, pos: [f64; 3], motion: [f64; 3])
    {
        fire(WorldRequest::Particle { world: self.dimension, name: name.to_owned(), pos, motion });
    }

    pub fn explode(self, pos: [f64; 3], power: f32) -> Result<()>
    {
        expectUnit(call(WorldRequest::Explode { world: self.dimension, pos, power }))
    }

    pub fn tileData<T: DeserializeOwned + Default>(self, pos: BlockPos) -> T
    {
        fetchData(call(StoredRequest::TileData { world: self.dimension, pos }))
    }

    pub fn setTileData<T: Serialize>(self, pos: BlockPos, value: &T) -> Result<()>
    {
        expectUnit(call(StoredRequest::SetTileData { world: self.dimension, pos, data: encodeStored(value) }))
    }

    pub fn tileSlot(self, pos: BlockPos, slot: i32) -> Option<ItemStack>
    {
        expectStack(call(InventoryRequest::TileSlot { world: self.dimension, pos, slot }))
            .ok()
            .flatten()
            .map(ItemStack::fromRaw)
    }

    /// needs api 2.5 to keep components
    pub fn setTileSlot(self, pos: BlockPos, slot: i32, stack: Option<ItemStack>) -> Result<()>
    {
        let stack: Option<StackData> = stack.map(|stack| stack.raw()).transpose()?;
        expectUnit(call(InventoryRequest::SetTileSlot { world: self.dimension, pos, slot, stack }))
    }

    /// needs api 2.6
    pub fn blocks(self, min: BlockPos, max: BlockPos) -> Result<BlockBox>
    {
        let (low, high): (BlockPos, BlockPos) = (corner(min, max, i32::min), corner(min, max, i32::max));
        let [stepX, stepY, stepZ]: [i32; 3] = strides(low, high);
        let mut states: Vec<u32> = Vec::new();

        for y in (low.y..=high.y).step_by(stepY as usize)
        {
            for z in (low.z..=high.z).step_by(stepZ as usize)
            {
                for x in (low.x..=high.x).step_by(stepX as usize)
                {
                    let end: BlockPos = BlockPos::new(
                        x.saturating_add(stepX - 1).min(high.x),
                        y.saturating_add(stepY - 1).min(high.y),
                        z.saturating_add(stepZ - 1).min(high.z),
                    );
                    let request: WorldRequest =
                        WorldRequest::Blocks { world: self.dimension, min: BlockPos::new(x, y, z), max: end };
                    states.extend(crate::reply::expectBlocks(call(request))?);
                }
            }
        }

        Ok(BlockBox { min: low, max: high, states })
    }

    /// needs api 2.6
    pub fn blocksAt(self, positions: &[BlockPos]) -> Result<Vec<(i32, i32)>>
    {
        let mut cells: Vec<(i32, i32)> = Vec::with_capacity(positions.len());
        for part in positions.chunks(mod_protocol::abi::BLOCKS_LIMIT)
        {
            let request: WorldRequest = WorldRequest::BlocksAt { world: self.dimension, positions: part.to_vec() };
            cells.extend(crate::reply::expectBlocks(call(request))?.into_iter().map(split));
        }
        Ok(cells)
    }

    /// needs api 2.5
    pub fn extractWhole(
        self,
        pos: BlockPos,
        face: i32,
        filter: Option<crate::ItemFilter>,
        max: i32,
        simulate: bool,
    ) -> Result<Option<WholeStack>>
    {
        let request: InventoryRequest =
            InventoryRequest::ExtractWhole { world: self.dimension, pos, face, filter, max, simulate };
        crate::reply::expectWhole(call(request))
    }

    /// needs api 2.5 and returns the leftover count
    pub fn insertWhole(self, pos: BlockPos, face: i32, whole: WholeStack, simulate: bool) -> Result<i32>
    {
        expectInt(call(InventoryRequest::InsertWhole { world: self.dimension, pos, face, whole, simulate }))
    }

    /// needs api 2.5
    pub fn dropWhole(self, pos: [f64; 3], whole: WholeStack, motion: [f64; 3], delay: i32) -> Result<Entity>
    {
        let id: i32 =
            expectInt(call(InventoryRequest::DropWhole { world: self.dimension, pos, whole, motion, delay }))?;
        Ok(Entity { world: self, id })
    }
}

/// needs api 2.6
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BlockBox
{
    pub min: BlockPos,
    pub max: BlockPos,
    pub states: Vec<u32>,
}

impl BlockBox
{
    pub fn block(&self, pos: BlockPos) -> i32 { self.at(pos).0 }

    pub fn meta(&self, pos: BlockPos) -> i32 { self.at(pos).1 }

    fn at(&self, pos: BlockPos) -> (i32, i32)
    {
        let inside: bool = corner(pos, self.min, i32::max) == pos && corner(pos, self.max, i32::min) == pos;
        if !inside
        {
            return (0, 0);
        }

        let width: i32 = self.max.x - self.min.x + 1;
        let depth: i32 = self.max.z - self.min.z + 1;
        let index: i32 = ((pos.y - self.min.y) * depth + pos.z - self.min.z) * width + pos.x - self.min.x;
        self.states.get(index as usize).copied().map_or((0, 0), split)
    }
}

const META_BITS: u32 = 4;
const META_MASK: u32 = 15;

fn split(state: u32) -> (i32, i32) { ((state >> META_BITS) as i32, (state & META_MASK) as i32) }

fn corner(a: BlockPos, b: BlockPos, pick: fn(i32, i32) -> i32) -> BlockPos
{
    BlockPos::new(pick(a.x, b.x), pick(a.y, b.y), pick(a.z, b.z))
}

// whole layers then whole rows then part rows
fn strides(low: BlockPos, high: BlockPos) -> [i32; 3]
{
    let limit: i64 = mod_protocol::abi::BLOCKS_LIMIT as i64;
    let width: i64 = span(low.x, high.x);
    let depth: i64 = span(low.z, high.z);
    let x: i64 = width.min(limit);
    let z: i64 = if x < width
    {
        1
    }
    else
    {
        (limit / width).clamp(1, depth)
    };
    let y: i64 = if z < depth
    {
        1
    }
    else
    {
        (limit / (width * depth)).max(1)
    };

    [x as i32, y as i32, z as i32]
}

fn span(from: i32, to: i32) -> i64 { i64::from(to) - i64::from(from) + 1 }

/// needs api 2.5 and simulate only looks
pub fn takeWhole(at: StackRef, count: i32, simulate: bool) -> Result<Option<WholeStack>>
{
    crate::reply::expectWhole(call(InventoryRequest::TakeWhole { at, count, simulate }))
}

/// needs api 2.5 and returns the leftover count
pub fn putWhole(at: StackRef, whole: WholeStack, simulate: bool) -> Result<i32>
{
    expectInt(call(InventoryRequest::PutWhole { at, whole, simulate }))
}

/// needs api 2.5 and returns the moved count
pub fn moveStack(from: StackRef, to: StackRef, count: i32) -> Result<i32>
{
    expectInt(call(InventoryRequest::MoveStack { from, to, count }))
}

pub fn stackComponent<T: DeserializeOwned + Default>(at: StackRef, component: &str) -> T
{
    let Ok(component) = Identifier::parse(component)
    else
    {
        return T::default();
    };

    fetchData(call(StoredRequest::StackComponent { at, component }))
}

/// an empty value removes the component
pub fn setStackComponent<T: Serialize>(at: StackRef, component: &str, value: &T) -> Result<()>
{
    let component: Identifier = Identifier::parse(component)?;
    expectUnit(call(StoredRequest::SetStackComponent { at, component, data: encodeStored(value) }))
}

pub fn worldData<T: DeserializeOwned + Default>(key: &str) -> T
{
    fetchData(call(StoredRequest::WorldData { key: key.to_owned() }))
}

/// argb rows from the top left
pub fn setDynamicTexture(name: &str, width: u32, height: u32, pixels: Vec<u32>) -> crate::Result<()>
{
    let name: Identifier = crate::ownIdentifier(name)?;
    expectUnit(call(ScreenRequest::SetDynamicTexture { name, width, height, pixels }))
}

pub fn setWorldData<T: Serialize>(key: &str, value: &T)
{
    fire(StoredRequest::SetWorldData { key: key.to_owned(), data: encodeStored(value) });
}

pub fn sharedData<T: DeserializeOwned + Default>(key: &str) -> T
{
    fetchData(call(StoredRequest::SharedData { key: key.to_owned() }))
}

pub fn setSharedData<T: Serialize>(key: &str, value: &T) -> Result<()>
{
    expectUnit(call(StoredRequest::SetSharedData { key: key.to_owned(), data: encodeStored(value) }))
}

pub fn paintSprite(texture: &str, size: u32, pixels: Vec<u32>) -> Result<()>
{
    let texture: Identifier = Identifier::parse(texture).map_err(|error| Error(format!("bad sprite name: {error}")))?;
    expectUnit(call(ScreenRequest::PaintSprite { texture, size, pixels }))
}

pub fn spritePixels(texture: &str) -> Option<(u32, Vec<u32>)>
{
    let texture: Identifier = Identifier::parse(texture).ok()?;

    match call(ScreenRequest::SpritePixels { texture })
    {
        HostReply::Pixels { size, pixels } if size > 0 => Some((size, pixels)),
        _ => None,
    }
}

pub fn craftResult(grid: &[Option<ItemStack>; 9]) -> Option<ItemStack>
{
    let grid: Vec<Option<StackData>> =
        grid.iter().map(|slot| slot.as_ref().and_then(|stack| stack.raw().ok())).collect();
    expectStack(call(InventoryRequest::CraftResult { grid })).ok().flatten().map(ItemStack::fromRaw)
}

/// follows shared `c:` tags
pub fn unified(stack: &ItemStack) -> ItemStack
{
    let Ok(raw) = stack.raw()
    else
    {
        return stack.clone();
    };

    expectStack(call(RegistryRequest::Unified { stack: raw }))
        .ok()
        .flatten()
        .map_or_else(|| stack.clone(), ItemStack::fromRaw)
}

pub fn containerItem(stack: &ItemStack) -> Option<ItemStack>
{
    let stack: StackData = stack.raw().ok()?;
    expectStack(call(RegistryRequest::ContainerItem { stack })).ok().flatten().map(ItemStack::fromRaw)
}

pub fn fuelTicks(stack: &ItemStack) -> i32
{
    let Ok(stack) = stack.raw()
    else
    {
        return 0;
    };

    expectInt(call(RegistryRequest::FuelTicks { stack })).unwrap_or(0)
}

pub fn itemCatalog() -> Vec<ItemStack>
{
    match call(ViewerRequest::ItemCatalog)
    {
        HostReply::Stacks(stacks) => stacks.into_iter().map(ItemStack::fromRaw).collect(),
        _ => Vec::new(),
    }
}

pub fn mobList() -> Vec<Identifier>
{
    match call(EntityRequest::MobList)
    {
        HostReply::Ids(ids) => ids,
        _ => Vec::new(),
    }
}

pub fn recipeList() -> Vec<RecipeView>
{
    match call(ViewerRequest::RecipeList)
    {
        HostReply::Recipes(recipes) => recipes,
        _ => Vec::new(),
    }
}

pub fn lootList() -> Vec<LootView>
{
    match call(ViewerRequest::LootList)
    {
        HostReply::Loot(tables) => tables,
        _ => Vec::new(),
    }
}

pub fn machineList() -> Vec<MachineView>
{
    match call(ViewerRequest::MachineList)
    {
        HostReply::Machines(machines) => machines,
        _ => Vec::new(),
    }
}

pub fn rollLoot(table: &Identifier, seed: i64) -> Vec<ItemStack>
{
    match call(InventoryRequest::RollLoot { table: table.clone(), seed })
    {
        HostReply::Stacks(stacks) => stacks.into_iter().map(ItemStack::fromRaw).collect(),
        _ => Vec::new(),
    }
}

/// changes on remaps and recipe rebuilds
pub fn contentGeneration() -> i32 { expectInt(call(ViewerRequest::ContentGeneration)).unwrap_or(0) }

/// reserves an atlas slot while registering
pub fn terrainSlot(texture: &str) -> Option<i32>
{
    expectInt(call(ScreenRequest::TerrainSlot { texture: texture.to_owned() })).ok().filter(|slot| *slot >= 0)
}

/// only while registering
pub fn terrainTiles(texture: &str, columns: i32, rows: i32) -> crate::Result<()>
{
    expectUnit(call(ScreenRequest::TerrainTiles { texture: texture.to_owned(), columns, rows }))
}

pub fn tileName(texture: &str, column: i32, row: i32) -> String
{
    let (namespace, path): (&str, &str) = texture.split_once(':').unwrap_or(("minecraft", texture));
    format!("loader:tiles/{namespace}/{path}/{column}_{row}")
}

/// reserves a sheet slot while registering
pub fn itemSlot(texture: &str) -> Option<i32>
{
    expectInt(call(ScreenRequest::ItemSlot { texture: texture.to_owned() })).ok().filter(|slot| *slot >= 0)
}

pub fn textWidth(text: &str) -> i32 { expectInt(call(ScreenRequest::TextWidth { text: text.to_owned() })).unwrap_or(0) }

pub fn screenSize() -> Option<[i32; 2]>
{
    match call(ScreenRequest::ScreenSize)
    {
        HostReply::Size(width, height) => Some([width, height]),
        _ => None,
    }
}

/// needs api 2.1
pub fn clipboard() -> Option<String>
{
    match call(ScreenRequest::Clipboard)
    {
        HostReply::Text(text) => Some(text),
        _ => None,
    }
}

pub fn localPlayer() -> Option<Player>
{
    expectEntity(call(PlayerRequest::LocalPlayer)).map(|info| Player { id: info.id })
}

pub fn isClient() -> bool { expectBool(call(MetaRequest::IsClient)).unwrap_or(false) }

pub fn isLoaded(modid: &str) -> bool
{
    expectBool(call(MetaRequest::IsLoaded { modid: modid.to_owned() })).unwrap_or(false)
}

pub fn modName(modid: &str) -> String
{
    expectText(call(MetaRequest::ModName { modid: modid.to_owned() })).unwrap_or_default()
}

pub fn translate(key: &str) -> String
{
    expectText(call(MetaRequest::Translate { key: key.to_owned() })).unwrap_or_else(|_| key.to_owned())
}

fn colorizer(foliage: bool, temperature: f64, rainfall: f64) -> u32
{
    const WHITE: u32 = 0xFFFFFF;

    expectInt(call(WorldgenRequest::Colorizer { foliage, temperature, rainfall }))
        .map_or(WHITE, |color| color as u32 & WHITE)
}

pub fn grassColor(temperature: f64, rainfall: f64) -> u32 { colorizer(false, temperature, rainfall) }

pub fn foliageColor(temperature: f64, rainfall: f64) -> u32 { colorizer(true, temperature, rainfall) }

pub fn damageType() -> Option<Identifier> { expectId(call(EntityRequest::DamageType)) }

#[cfg(test)]
mod tests
{
    use super::*;

    const LIMIT: i32 = mod_protocol::abi::BLOCKS_LIMIT as i32;

    fn cube(width: i32, height: i32, depth: i32) -> [i32; 3]
    {
        strides(BlockPos::new(-8, 0, -8), BlockPos::new(width - 9, height - 1, depth - 9))
    }

    #[test]
    fn aBoxReadSplitsByLayersThenRowsThenRowParts()
    {
        assert_eq!(cube(16, 128, 16), [16, 128, 16]);
        assert_eq!(cube(64, 128, 64), [64, 8, 64]);
        assert_eq!(cube(256, 4, 256), [256, 1, 128]);
        assert_eq!(cube(LIMIT + 1, 2, 3), [LIMIT, 1, 1]);
        assert_eq!(strides(BlockPos::new(i32::MIN, 0, 0), BlockPos::new(i32::MAX, 0, 0)), [LIMIT, 1, 1]);
    }
}
