use crate::Identifier;
use crate::abi::{BlockPos, GameRuleValue, StackData, StateData};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum WorldRequest
{
    IsAuthority
    {
        world: i32
    },

    GetBlock
    {
        world: i32, pos: BlockPos
    },

    GetMeta
    {
        world: i32, pos: BlockPos
    },

    SetBlock
    {
        world: i32, pos: BlockPos, block: i32, meta: i32, notify: bool
    },

    SetMeta
    {
        world: i32, pos: BlockPos, meta: i32
    },

    Lightning
    {
        world: i32, pos: [f64; 3]
    },

    BlockEffect
    {
        world: i32, pos: BlockPos, block: i32, meta: i32
    },

    NotifyNeighbors
    {
        world: i32, pos: BlockPos, block: i32
    },

    ScheduleTick
    {
        world: i32, pos: BlockPos, block: i32, delay: i32
    },

    MarkForRender
    {
        world: i32, pos: BlockPos
    },

    Light
    {
        world: i32, pos: BlockPos
    },

    IsPowered
    {
        world: i32, pos: BlockPos
    },

    WorldTime
    {
        world: i32
    },

    WorldRandom
    {
        world: i32, bound: i32
    },

    PlaySound
    {
        world: i32, pos: [f64; 3], sound: String, volume: f32, pitch: f32
    },

    Particle
    {
        world: i32, name: String, pos: [f64; 3], motion: [f64; 3]
    },

    Explode
    {
        world: i32, pos: [f64; 3], power: f32
    },

    Height
    {
        world: i32, x: i32, z: i32
    },

    RayTrace
    {
        world: i32, from: [f64; 3], to: [f64; 3], liquids: bool
    },

    SetWorldTime
    {
        time: i64
    },

    SetSkyTime
    {
        world: i32, time: Option<i64>
    },

    DropBlockItems
    {
        world: i32, pos: BlockPos, block: i32, meta: i32
    },

    BlockState
    {
        world: i32, pos: BlockPos
    },

    SetBlockState
    {
        world: i32, pos: BlockPos, state: StateData, notify: bool
    },

    SetSpawner
    {
        world: i32, pos: BlockPos, entity: String
    },

    RandomTick
    {
        world: i32, pos: BlockPos
    },

    Fertilize
    {
        world: i32, pos: BlockPos
    },

    SwapBlock
    {
        world: i32, pos: BlockPos, block: i32, meta: i32
    },

    Weather
    {
        world: i32, raining: bool, thundering: bool, ticks: i32
    },

    GameRule
    {
        rule: Identifier
    },

    SetGameRule
    {
        rule: Identifier, value: GameRuleValue
    },

    FluidAt
    {
        world: i32, pos: BlockPos
    },

    BlockDrops
    {
        world: i32, pos: BlockPos
    },

    PlaceBlock
    {
        world: i32, pos: BlockPos, face: i32, stack: StackData
    },

    BlastBlock
    {
        world: i32, pos: BlockPos, chance: f32
    },

    BlockDensity
    {
        world: i32, from: [f64; 3], id: i32
    },

    BlockDropStack
    {
        world: i32, pos: BlockPos
    },

    ExplodeWith
    {
        world: i32, at: [f64; 3], power: f32, drop: f32, damage: f32, fire: bool
    },

    CheckLeafDecay
    {
        world: i32, pos: BlockPos
    },

    BlockEvent
    {
        world: i32, pos: BlockPos, kind: i32, data: i32
    },

    Difficulty
    {
        world: i32
    },

    HasTile
    {
        world: i32, pos: BlockPos
    },

    /// x fastest then z then y
    Blocks
    {
        world: i32, min: BlockPos, max: BlockPos
    },

    BlocksAt
    {
        world: i32, positions: Vec<BlockPos>
    },
}

pub const BLOCKS_LIMIT: usize = 32768;
