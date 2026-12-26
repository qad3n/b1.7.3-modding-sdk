use super::{
    BlockCtx, BlockPos, ChunkInfo, DrawList, EnergyDemand, EntityInfo, EventEnvelope, FaceOverlay, FluidStack, Handle,
    OverlayOp, PlayerLayer, Pose, PoseInput, ScreenOp, Sender, SpawnEntry, StackData, StateData, WholeStack,
};
use crate::Identifier;
use crate::spec::CreatureKind;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum BlockCall
{
    Activated
    {
        ctx: BlockCtx, player: i32
    },

    Clicked
    {
        ctx: BlockCtx, player: i32
    },

    Added
    {
        ctx: BlockCtx
    },

    Removed
    {
        ctx: BlockCtx
    },

    Placed
    {
        ctx: BlockCtx, face: i32
    },

    PlacedBy
    {
        ctx: BlockCtx, entity: i32
    },

    NeighborChanged
    {
        ctx: BlockCtx, neighbor: i32
    },

    UpdateTick
    {
        ctx: BlockCtx
    },

    RandomDisplayTick
    {
        ctx: BlockCtx
    },

    EntityCollided
    {
        ctx: BlockCtx, entity: i32
    },

    EntityWalking
    {
        ctx: BlockCtx, entity: i32
    },

    DestroyedByPlayer
    {
        ctx: BlockCtx
    },

    DestroyedByExplosion
    {
        ctx: BlockCtx
    },

    Harvest
    {
        ctx: BlockCtx, player: i32
    },

    CanPlaceAt
    {
        ctx: BlockCtx
    },

    CanStay
    {
        ctx: BlockCtx
    },

    PoweringTo
    {
        ctx: BlockCtx, direction: i32
    },

    IndirectlyPoweringTo
    {
        ctx: BlockCtx, direction: i32
    },

    CanProvidePower
    {
        block: i32
    },

    Texture
    {
        face: i32, meta: i32
    },

    ColorMultiplier
    {
        ctx: BlockCtx
    },

    /// -1 keeps the metadata texture
    FaceTexture
    {
        ctx: BlockCtx, face: i32
    },

    /// negative keeps beta strength
    Strength
    {
        ctx: BlockCtx, player: i32
    },

    Overlay
    {
        ctx: BlockCtx, face: i32
    },

    /// answers six Bytes by face
    FaceRotation
    {
        ctx: BlockCtx
    },

    Connections
    {
        ctx: BlockCtx
    },

    /// negative keeps the light
    Brightness
    {
        ctx: BlockCtx, base: f32
    },

    /// negative keeps the texture
    StateTexture
    {
        face: i32, state: StateData
    },

    BlockEvent
    {
        ctx: BlockCtx, kind: i32, data: i32
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ItemCall
{
    RightClick
    {
        world: i32, player: i32, stack: StackData
    },

    UseOnBlock
    {
        world: i32, player: i32, stack: StackData, pos: BlockPos, face: i32
    },

    HitEntity
    {
        stack: StackData, target: i32, attacker: i32
    },

    InteractEntity
    {
        stack: StackData, target: i32, player: i32
    },

    BlockDestroyed
    {
        stack: StackData, block: i32, pos: BlockPos, player: i32
    },

    Icon
    {
        damage: i32
    },

    StrVsBlock
    {
        stack: StackData, block: i32
    },

    CanHarvest
    {
        block: i32
    },

    Crafted
    {
        stack: StackData, player: i32
    },

    UseDuration
    {
        stack: StackData
    },

    UseAction
    {
        stack: StackData
    },

    UsingTick
    {
        world: i32, player: i32, stack: StackData, left: i32
    },

    StoppedUsing
    {
        world: i32, player: i32, stack: StackData, left: i32
    },

    UseFinish
    {
        world: i32, player: i32, stack: StackData
    },

    /// -1 keeps the icon
    UseIcon
    {
        stack: StackData, used: i32
    },

    /// answers Unit to keep the item name
    Name
    {
        stack: StackData
    },

    /// -1 keeps the icon
    IconStack
    {
        stack: StackData
    },
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum UseAction
{
    #[default]
    None,
    Eat,
    Drink,
    Block,
    Bow,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum EntityCall
{
    Tick
    {
        entity: EntityInfo
    },

    LivingUpdate
    {
        entity: EntityInfo
    },

    Interact
    {
        entity: EntityInfo, player: i32
    },

    Hurt
    {
        entity: EntityInfo, source: Option<i32>, amount: i32
    },

    Death
    {
        entity: EntityInfo, source: Option<i32>
    },

    CanSpawn
    {
        entity: EntityInfo
    },

    Pose
    {
        input: PoseInput
    },

    Ai
    {
        entity: EntityInfo
    },

    /// false leaves the move to the template
    Travel
    {
        entity: EntityInfo, strafe: f32, forward: f32
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum EffectCall
{
    Added
    {
        entity: EntityInfo, effect: Identifier, level: i32
    },

    Tick
    {
        entity: EntityInfo, effect: Identifier, level: i32, ticks: i32
    },

    Removed
    {
        entity: EntityInfo, effect: Identifier
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum TileCall
{
    Tick
    {
        ctx: BlockCtx
    },

    Removed
    {
        ctx: BlockCtx
    },

    Pose
    {
        ctx: BlockCtx, partial: f32, ticks: i32
    },

    InsertItem
    {
        ctx: BlockCtx, face: i32, stack: StackData, simulate: bool
    },

    ExtractItem
    {
        ctx: BlockCtx, face: i32, max: i32, simulate: bool
    },

    EnergyDemand
    {
        ctx: BlockCtx, face: i32
    },

    ReceiveEnergy
    {
        ctx: BlockCtx, face: i32, kind: Identifier, amount: i64, simulate: bool
    },

    FillFluid
    {
        ctx: BlockCtx, face: i32, stack: FluidStack, simulate: bool
    },

    DrainFluid
    {
        ctx: BlockCtx, face: i32, max: i32, simulate: bool
    },

    TakeOutput
    {
        ctx: BlockCtx, slot: i32, count: i32, player: i32
    },

    InsertWhole
    {
        ctx: BlockCtx, face: i32, whole: WholeStack, simulate: bool
    },

    ExtractWhole
    {
        ctx: BlockCtx, face: i32, max: i32, simulate: bool
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Lifecycle
{
    Register(String),
    InterMod,
    Remapped,
    ConfigChanged(String),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum GuestCall
{
    Lifecycle(Lifecycle),
    Block
    {
        handle: Handle,
        call: BlockCall,
    },

    Item
    {
        handle: Handle,
        call: ItemCall,
    },

    Entity
    {
        handle: Handle,
        call: EntityCall,
    },

    Tile
    {
        handle: Handle,
        call: TileCall,
    },

    Event
    {
        handler: Handle,
        event: EventEnvelope,
    },

    Command
    {
        handler: Handle,
        sender: Sender,
        args: Vec<String>,
    },

    Key
    {
        handler: Handle,
        pressed: bool,
    },

    Channel
    {
        handler: Handle,
        player: i32,
        data: Vec<u8>,
    },

    Screen
    {
        handler: Handle,
        op: ScreenOp,
    },

    Hud
    {
        handler: Handle,
        partial: f32,
        width: i32,
        height: i32,
    },

    Overlay
    {
        handler: Handle,
        op: OverlayOp,
    },

    PlayerLayers
    {
        handler: Handle,
        player: EntityInfo,
        synced: Vec<u8>,
    },

    Service
    {
        handler: Handle,
        method: String,
        args: Vec<u8>,
    },

    Lookup
    {
        handler: Handle,
        world: i32,
        pos: BlockPos,
        side: i32,
        method: String,
        args: Vec<u8>,
    },

    InterMod
    {
        from: String,
        kind: String,
        data: Vec<u8>,
    },

    Generate
    {
        handler: Handle,
        chunk: ChunkInfo,
    },

    Terrain
    {
        handler: Handle,
        chunk: ChunkInfo,
    },

    Tooltip
    {
        handler: Handle,
        stack: StackData,
    },

    BiomeSource
    {
        handler: Handle,
        chunk: ChunkInfo,
    },

    WorldRender
    {
        handler: Handle,
        partial: f32,
        camera: [f64; 3],
    },

    Spawns
    {
        handler: Handle,
        world: i32,
        kind: CreatureKind,
        pos: BlockPos,
    },

    StructureFinder
    {
        handler: Handle,
        seed: i64,
        chunk_x: i32,
        chunk_z: i32,
    },

    Effect
    {
        handle: Handle,
        call: EffectCall,
    },

    Feature
    {
        handler: Handle,
        call: FeatureCall,
    },

    LootCondition
    {
        handler: Handle,
        context: LootContext,
    },

    LootCount
    {
        handler: Handle,
        context: LootContext,
    },

    /// empty Bytes skips the player
    ConfigTask
    {
        handler: Handle,
        player: String,
    },

    /// answers Error to refuse the join
    ConfigTaskData
    {
        handler: Handle,
        data: Vec<u8>,
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum GuestReply
{
    Layers(Vec<PlayerLayer>),
    Unit,
    Bool(bool),
    Int(i32),
    Float(f32),
    Bytes(Vec<u8>),
    Stack(Option<StackData>),
    Use
    {
        handled: bool,
        stack: Option<StackData>,
    },
    Event(EventEnvelope),
    Draw(DrawList),
    Error(String),
    /// indexed `x<<11|z<<7|y`
    Chunk
    {
        blocks: Vec<u32>,
        meta: Vec<u8>,
    },
    Pose(Pose),
    Lines(Vec<String>),
    /// larger indices need BiomesWide
    Biomes
    {
        biomes: Vec<u8>,
    },

    /// an absent list keeps the biome list
    Spawns
    {
        entries: Option<Vec<SpawnEntry>>,
    },
    Overlay(Option<FaceOverlay>),
    Long(i64),
    Demand(Option<EnergyDemand>),
    Fluid(Option<FluidStack>),
    Whole(Option<WholeStack>),
    /// escape still reaches the screen
    Captured,
    BiomesWide
    {
        biomes: Vec<u32>,
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct LootContext
{
    pub world: i32,
    pub pos: Option<BlockPos>,
    pub state: Option<StateData>,
    pub entity: Option<i32>,
    pub killer: Option<i32>,
    pub tool: Option<StackData>,
    pub seed: i64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct FeatureCall
{
    pub world: i32,
    pub origin: BlockPos,
    pub seed: i64,
    pub chunk: bool,
}
