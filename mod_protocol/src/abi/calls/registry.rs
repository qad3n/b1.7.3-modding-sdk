use crate::Identifier;
use crate::abi::{MapTarget, RegistryKind, StackData, StateData};
use crate::spec::TagEntry;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum RegistryRequest
{
    TagValues
    {
        registry: RegistryKind, tag: Identifier
    },

    Resolve
    {
        registry: RegistryKind, id: Identifier
    },

    NameOf
    {
        registry: RegistryKind, numeric: i32
    },

    BlockInfo
    {
        block: i32
    },

    DisplayName
    {
        stack: StackData
    },

    MaxDamage
    {
        item: i32
    },

    BlockMapColor
    {
        block: i32
    },

    AddTagEntries
    {
        registry: RegistryKind,
        tag: Identifier,
        #[serde(with = "crate::wire::named")]
        entries: Vec<TagEntry>,
        replace: bool,
    },

    TagsOf
    {
        registry: RegistryKind, id: Identifier
    },

    ContainerItem
    {
        stack: StackData
    },

    FuelTicks
    {
        stack: StackData
    },

    Unified
    {
        stack: StackData
    },

    ItemInfo
    {
        stack: StackData
    },

    ExplosionResistance
    {
        block: i32
    },

    /// answers id and metadata as Size
    ResolveState
    {
        state: StateData
    },

    DescribeState
    {
        block: i32, meta: i32
    },

    RegistryList
    {
        registry: RegistryKind
    },

    CreateRegistry
    {
        name: String, synced: bool
    },

    AddRegistryEntry
    {
        registry: Identifier, name: String, value: String
    },

    RegistryEntries
    {
        registry: Identifier
    },

    AddRegistryTag
    {
        registry: Identifier,
        tag: Identifier,
        #[serde(with = "crate::wire::named")]
        entries: Vec<crate::spec::TagEntry>,
        replace: bool,
    },

    RegistryTagValues
    {
        registry: Identifier, tag: Identifier
    },

    CreateDataMap
    {
        name: String, target: MapTarget, synced: bool
    },

    /// applies remove last
    SetDataMapValues
    {
        map: Identifier,
        #[serde(with = "crate::wire::named")]
        values: Vec<(crate::spec::TagRef, String)>,
        remove: Vec<crate::spec::TagRef>,
        replace: bool,
    },

    DataMapValue
    {
        map: Identifier, id: Identifier
    },

    DataMapEntries
    {
        map: Identifier
    },
}
