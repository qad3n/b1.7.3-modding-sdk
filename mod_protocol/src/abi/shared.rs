use super::{FluidStack, StackData};
use crate::Identifier;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ContainerSwap
{
    pub stack: Option<StackData>,
    pub fluid: FluidStack,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LootTarget
{
    Block,
    Entity,
    Chest,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct JobMatch
{
    pub index: u32,
    pub slots: Vec<u32>,
    pub inputs: Vec<crate::spec::JobInputSpec>,
    pub outputs: Vec<JobOutput>,
    pub fluid_inputs: Vec<FluidStack>,
    pub fluid_outputs: Vec<FluidStack>,
    /// fuel timed jobs hold the fuel value
    pub duration: i32,
    pub energy_in: Option<crate::spec::JobEnergySpec>,
    pub energy_out: Option<crate::spec::JobEnergySpec>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct JobOutput
{
    pub stack: Option<StackData>,
    pub count: i32,
    pub chance: f32,
    pub from_input: Option<u32>,
    pub damage: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Worn
{
    pub slot: Identifier,
    pub icon: Option<String>,
    pub stack: Option<StackData>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum GameRuleValue
{
    Bool(bool),
    Int(i32),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct EnergyDemand
{
    pub kind: Identifier,
    pub min: i64,
    pub max: i64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct EnergyLevel
{
    pub kind: Identifier,
    pub stored: i64,
    pub capacity: i64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct TankLevel
{
    pub fluid: Option<Identifier>,
    pub amount: i32,
    pub capacity: i32,
}

pub mod capability
{
    pub const ITEMS: i32 = 1;
    pub const FLUIDS: i32 = 2;
    pub const ENERGY: i32 = 4;
    pub const HANDLER: i32 = 8;
}

/// add then base sum then total product
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ModifierOperation
{
    Add,
    MultiplyBase,
    MultiplyTotal,
}

/// new fields go at the end
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntityField
{
    FallDistance,
    OnGround,
    Sneaking,
    InWater,
    Riding,
    FireTicks,
    Air,
    TicksExisted,
    /// -1 for none and read only
    RidingId,
    RiderId,
    MoveForward,
    MoveStrafe,
    Jumping,
    Yaw,
    Pitch,
    /// -1 for none
    TargetId,
    AttackStrength,
    Width,
    Height,
    /// read only
    SwingProgress,
    Block,
    /// read only
    Collided,
    /// writing heals or hurts without a hit
    Health,
    /// feet height and read only
    Bottom,
    MoveSpeed,
    StepHeight,
    MaxHealth,
    Invisible,
    /// -1 for nobody and -2 for other entities
    Shooter,
    /// removed at 20
    DeathTime,
    BlockMeta,
    /// read only
    ItemInUse,
    /// read only
    InLava,
    /// read only
    Slipperiness,
    PickupDelay,
    /// 1 chest and 2 furnace and read only
    MinecartType,
    /// must be set on both sides
    Seat,
    BodyYaw,
    Fuse,
}
