use crate::Identifier;
use crate::abi::{BlockPos, FluidStack, Handle};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum SharedRequest
{
    ProvideService
    {
        name: Identifier, version: u32, handler: Handle
    },

    CallService
    {
        name: Identifier, version: u32, method: String, args: Vec<u8>
    },

    HasService
    {
        name: Identifier, version: u32
    },

    RegisterLookup
    {
        api: Identifier, block: Identifier, handler: Handle
    },

    CallLookup
    {
        api: Identifier, world: i32, pos: BlockPos, side: i32, method: String, args: Vec<u8>
    },

    SendInterMod
    {
        to: String, kind: String, data: Vec<u8>
    },

    Capabilities
    {
        world: i32, pos: BlockPos, face: i32
    },

    EnergyDemand
    {
        world: i32, pos: BlockPos, face: i32, kind: Identifier
    },

    SendEnergy
    {
        world: i32, pos: BlockPos, face: i32, kind: Identifier, amount: i64, simulate: bool
    },

    FillFluid
    {
        world: i32, pos: BlockPos, face: i32, stack: FluidStack, simulate: bool
    },

    DrainFluid
    {
        world: i32, pos: BlockPos, face: i32, max: i32, simulate: bool
    },

    EnergyLevel
    {
        world: i32, pos: BlockPos, face: i32, kind: Identifier
    },

    TakeEnergy
    {
        world: i32, pos: BlockPos, face: i32, kind: Identifier, amount: i64, simulate: bool
    },

    SetEnergy
    {
        world: i32, pos: BlockPos, amount: i64
    },

    TankLevel
    {
        world: i32, pos: BlockPos
    },

    SetTank
    {
        world: i32, pos: BlockPos, stack: Option<FluidStack>
    },
}
