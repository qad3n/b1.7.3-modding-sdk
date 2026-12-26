use crate::Identifier;
use crate::abi::{BlockPos, FluidStack, StackData, StackRef, WholeStack};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum InventoryRequest
{
    InventorySlot
    {
        player: i32, slot: i32
    },

    SetInventorySlot
    {
        player: i32, slot: i32, stack: Option<StackData>
    },

    CursorStack
    {
        player: i32
    },

    SetCursorStack
    {
        player: i32, stack: Option<StackData>
    },

    TileSlot
    {
        world: i32, pos: BlockPos, slot: i32
    },

    SetTileSlot
    {
        world: i32, pos: BlockPos, slot: i32, stack: Option<StackData>
    },

    OpenSlot
    {
        player: i32, slot: i32
    },

    /// answers the leftover count
    InsertItem
    {
        world: i32, pos: BlockPos, face: i32, stack: StackData, simulate: bool
    },

    ExtractItem
    {
        world: i32, pos: BlockPos, face: i32, max: i32, simulate: bool
    },

    CraftResult
    {
        grid: Vec<Option<StackData>>
    },

    InventorySize
    {
        world: i32, pos: BlockPos
    },

    EntityInventorySize
    {
        world: i32, id: i32
    },

    EntitySlot
    {
        world: i32, id: i32, slot: i32
    },

    SetEntitySlot
    {
        world: i32, id: i32, slot: i32, stack: Option<StackData>
    },

    RollLoot
    {
        table: Identifier, seed: i64
    },

    MatchMachineJob
    {
        machine: Identifier, inputs: Vec<Option<StackData>>, fluids: Vec<FluidStack>
    },

    MachineFuel
    {
        machine: Identifier, stack: StackData, furnace: bool
    },

    ContainedFluid
    {
        stack: StackData
    },

    FillContainer
    {
        stack: StackData, fluid: Identifier
    },

    DrainContainer
    {
        stack: StackData
    },

    /// vanilla buckets first
    FluidContainers,

    ExtractMatching
    {
        world: i32,
        pos: BlockPos,
        face: i32,
        filter: crate::spec::ItemFilter,
        max: i32,
        simulate: bool,
    },

    TakeWhole
    {
        at: StackRef, count: i32, simulate: bool
    },

    /// answers the leftover count
    PutWhole
    {
        at: StackRef, whole: WholeStack, simulate: bool
    },

    MoveStack
    {
        from: StackRef, to: StackRef, count: i32
    },

    ExtractWhole
    {
        world: i32,
        pos: BlockPos,
        face: i32,
        filter: Option<crate::spec::ItemFilter>,
        max: i32,
        simulate: bool,
    },

    /// answers the leftover count
    InsertWhole
    {
        world: i32, pos: BlockPos, face: i32, whole: WholeStack, simulate: bool
    },

    DropWhole
    {
        world: i32, pos: [f64; 3], whole: WholeStack, motion: [f64; 3], delay: i32
    },

    GiveWhole
    {
        player: i32, whole: WholeStack
    },

    SlotAccepts
    {
        world: i32, pos: BlockPos, slot: i32, stack: StackData
    },

    OpenGrid
    {
        player: i32
    },

    GridSlot
    {
        player: i32, slot: i32
    },
}
