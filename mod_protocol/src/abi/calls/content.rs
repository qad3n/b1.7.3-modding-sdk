use crate::Identifier;
use crate::abi::{Handle, ItemModelSpec, LootTarget, RegistryKind};
use crate::spec::{
    BlockModifySpec, BlockSpec, BlockStatesSpec, EntitySpec, ItemSpec, LootSpec, MachineRecipeSpec, MachineSpec,
    RecipeSpec, SpawnModifySpec, TileEntitySpec,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ContentRequest
{
    RegisterBlock
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: BlockSpec,
    },

    RegisterItem
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: ItemSpec,
    },

    RegisterEntity
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: EntitySpec,
    },

    RegisterTileEntity
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: TileEntitySpec,
    },

    RegisterRecipe
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: RecipeSpec,
    },

    RemoveRecipe
    {
        id: Identifier
    },

    ReplaceBlock
    {
        id: Identifier,
        #[serde(with = "crate::wire::named")]
        spec: BlockSpec,
    },

    ModifyBlock
    {
        #[serde(with = "crate::wire::named")]
        spec: BlockModifySpec,
    },

    ModifySpawns
    {
        #[serde(with = "crate::wire::named")]
        spec: SpawnModifySpec,
    },

    RegisterBlockStates
    {
        block: Identifier,
        #[serde(with = "crate::wire::named")]
        spec: BlockStatesSpec,
    },

    SetLoot
    {
        registry: RegistryKind,
        target: Identifier,
        #[serde(with = "crate::wire::named")]
        spec: LootSpec,
    },

    TileModel
    {
        tile: Identifier,
        #[serde(with = "crate::wire::named")]
        model: crate::spec::EntityModelSpec,
    },

    RegisterFluid
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::FluidSpec,
    },

    RegisterEffect
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::EffectSpec,
    },

    RegisterParticle
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::ParticleSpec,
    },

    RegisterAchievement
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::AchievementSpec,
    },

    RegisterEffectBehavior
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::EffectSpec,
        behavior: crate::spec::Behavior<crate::spec::EffectMethod>,
    },

    RegisterAttribute
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::AttributeSpec,
    },

    RegisterGameRule
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::GameRuleSpec,
    },

    RegisterEnergy
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::EnergySpec,
    },

    BlockItemModel
    {
        block: Identifier,
        #[serde(with = "crate::wire::named")]
        model: ItemModelSpec,
    },

    TileStackLimit
    {
        tile: Identifier, limit: i32
    },

    SetChestLoot
    {
        table: Identifier,
        #[serde(with = "crate::wire::named")]
        spec: LootSpec,
    },

    RegisterMachine
    {
        name: Identifier,
        #[serde(with = "crate::wire::named")]
        spec: MachineSpec,
    },

    AddMachineRecipe
    {
        machine: Identifier,
        #[serde(with = "crate::wire::named")]
        recipe: MachineRecipeSpec,
    },

    AddWorkstation
    {
        machine: Identifier, item: Identifier
    },

    AddMachineFuel
    {
        machine: Identifier,
        #[serde(with = "crate::wire::named")]
        fuel: crate::spec::MachineFuelSpec,
    },

    RegisterAccessorySlot
    {
        name: Identifier,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::AccessorySlotSpec,
    },

    RegisterLootCondition
    {
        name: String, label: String, handler: Handle
    },

    RegisterLootCount
    {
        name: String, label: String, handler: Handle
    },

    AddConditionalPool
    {
        target: LootTarget,
        id: Identifier,
        #[serde(with = "crate::wire::named")]
        pool: crate::spec::ConditionalPoolSpec,
    },

    RegisterFluidContainer
    {
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::FluidContainerSpec,
    },

    AddMachineJobRules
    {
        machine: Identifier,
        #[serde(with = "crate::wire::named")]
        job: crate::spec::MachineJobSpec,
        #[serde(with = "crate::wire::named")]
        rules: Vec<crate::spec::JobInputRule>,
    },

    SetStateModel
    {
        block: Identifier,
        #[serde(with = "crate::wire::named")]
        model: crate::spec::StateModelSpec,
    },

    RegisterDamageType
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::DamageTypeSpec,
    },

    ModifyItem
    {
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::ItemModifySpec,
    },

    ModifyMachine
    {
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::MachineModifySpec,
    },

    RegisterComponent
    {
        name: String, synced: bool
    },

    RegisterStat
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: crate::spec::StatSpec,
    },

    TileScreenSync
    {
        tile: Identifier
    },
}
