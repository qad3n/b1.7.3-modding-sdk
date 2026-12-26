use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ViewerRequest
{
    ItemCatalog,

    RecipeList,

    ContentGeneration,

    LootList,

    MachineList,
}
