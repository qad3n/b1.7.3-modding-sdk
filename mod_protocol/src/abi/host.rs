use crate::Identifier;
use crate::abi::{
    BlockInfo, ContainerSwap, EnergyDemand, EnergyLevel, EntityInfo, FeatureInfo, FluidBlock, FluidStack, ItemInfo,
    JobMatch, Located, LootView, MachineView, RayHit, RecipeView, SpawnEntry, StackData, StateData, StructureStart,
    TankLevel, WholeStack, Worn,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum HostReply
{
    Unit,
    Bool(bool),
    Int(i32),
    Long(i64),
    Float(f32),
    Text(String),
    Bytes(Vec<u8>),
    Id(Option<Identifier>),
    Ids(Vec<Identifier>),
    Stack(Option<StackData>),
    Entity(Option<EntityInfo>),
    Entities(Vec<EntityInfo>),
    Size(i32, i32),
    Error(String),
    BlockInfo(Option<BlockInfo>),
    Hit(Option<RayHit>),
    State(Option<StateData>),
    Stacks(Vec<StackData>),
    Recipes(Vec<RecipeView>),
    Starts(Vec<StructureStart>),
    Located(Option<Located>),
    Double(f64),
    Demand(Option<EnergyDemand>),
    Fluid(Option<FluidStack>),
    FluidBlock(Option<FluidBlock>),
    ItemInfo(Option<ItemInfo>),
    Loot(Vec<LootView>),
    Machines(Vec<MachineView>),
    /// size 0 means none
    Pixels
    {
        size: u32,
        pixels: Vec<u32>,
    },
    Job(Option<JobMatch>),
    Accessories(Vec<Worn>),
    Features(Vec<FeatureInfo>),
    SpawnEntries(Vec<SpawnEntry>),
    Swap(Option<ContainerSwap>),
    FluidContainers(Vec<crate::spec::FluidContainerSpec>),
    Entries(Vec<(Identifier, String)>),
    Stored(Option<Vec<u8>>),
    Energy(Option<EnergyLevel>),
    Tank(Option<TankLevel>),
    Media(super::MediaStatus),
    Whole(Option<WholeStack>),
    /// id times 16 plus meta
    Blocks(Vec<u32>),
    Uid(Option<u64>),
}
