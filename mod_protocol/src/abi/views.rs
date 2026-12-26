use super::StackData;
use crate::Identifier;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct MachineView
{
    pub id: Identifier,
    pub title: String,
    pub workstations: Vec<StackData>,
    pub recipes: Vec<MachineRecipeView>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct MachineRecipeView
{
    pub inputs: Vec<MachineSlot>,
    pub outputs: Vec<MachineSlot>,
    pub notes: Vec<String>,
}

/// damage -1 takes any damage
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct MachineSlot
{
    pub stacks: Vec<StackData>,
    pub chance: f32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct LootView
{
    pub source: LootSource,
    pub rolls: i32,
    /// measured by rolling the drop code
    pub sampled: bool,
    pub drops: Vec<LootDrop>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum LootSource
{
    Block
    {
        block: i32, meta: i32
    },

    Entity
    {
        entity: Identifier
    },

    Chest
    {
        table: Identifier
    },
}

/// stack count is the minimum
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct LootDrop
{
    pub stack: StackData,
    pub max: i32,
    pub chance: f32,
    pub player: bool,
    pub note: Option<String>,
}

/// damage -1 takes any damage
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct RecipeView
{
    /// empty when added outside the loader
    pub id: Option<Identifier>,
    pub output: StackData,
    pub shape: RecipeShape,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum RecipeShape
{
    Shaped
    {
        width: i32, inputs: Vec<Option<StackData>>
    },

    Shapeless
    {
        inputs: Vec<StackData>
    },

    Smelting
    {
        input: StackData
    },
}
