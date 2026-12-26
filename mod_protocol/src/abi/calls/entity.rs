use crate::Identifier;
use crate::abi::{BlockPos, EntityField, ModifierOperation, StackData, WholeStack};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum EntityRequest
{
    SpawnEntity
    {
        world: i32, kind: Identifier, pos: [f64; 3], data: Vec<u8>
    },

    SpawnItem
    {
        world: i32, pos: [f64; 3], stack: StackData
    },

    Entity
    {
        world: i32, id: i32
    },

    EntitiesNear
    {
        world: i32, pos: [f64; 3], radius: f64
    },

    MoveEntity
    {
        world: i32, id: i32, pos: Option<[f64; 3]>, motion: Option<[f64; 3]>, rotation: Option<[f32; 2]>
    },

    KillEntity
    {
        world: i32, id: i32
    },

    MoveTowards
    {
        world: i32, id: i32, pos: BlockPos, speed: f32
    },

    EntityField
    {
        world: i32, id: i32, field: EntityField
    },

    EntitiesAlong
    {
        world: i32, from: [f64; 3], to: [f64; 3], radius: f64, exclude: Option<i32>
    },

    Mount
    {
        world: i32, id: i32, vehicle: Option<i32>
    },

    /// flags are true above zero
    SetEntityField
    {
        world: i32, id: i32, field: EntityField, value: f64
    },

    /// empty for anything but dropped items
    ItemEntityStack
    {
        world: i32, id: i32
    },

    /// empty outside a hit callback
    DamageType,

    DamageEntityAs
    {
        world: i32, id: i32, source: Option<i32>, amount: i32, kind: Identifier
    },

    SetModifier
    {
        world: i32,
        id: i32,
        attribute: Identifier,
        modifier: Identifier,
        amount: f64,
        operation: ModifierOperation,
    },

    RemoveModifier
    {
        world: i32, id: i32, attribute: Identifier, modifier: Identifier
    },

    AddEffect
    {
        world: i32, id: i32, effect: Identifier, level: i32, ticks: i32
    },

    RemoveEffect
    {
        world: i32, id: i32, effect: Identifier
    },

    /// -1 without the effect
    EffectLevel
    {
        world: i32, id: i32, effect: Identifier
    },

    Accelerate
    {
        world: i32, id: i32, strafe: f32, forward: f32, factor: f32
    },

    Step
    {
        world: i32, id: i32, motion: [f64; 3]
    },

    AnimateWalk
    {
        world: i32, id: i32
    },

    AttributeValue
    {
        world: i32, id: i32, attribute: Identifier
    },

    /// in numeric id order
    MobList,

    SetItemStack
    {
        world: i32, id: i32, stack: StackData
    },

    EntitiesIn
    {
        world: i32, min: [f64; 3], max: [f64; 3]
    },

    DropItem
    {
        world: i32, pos: [f64; 3], stack: StackData, motion: [f64; 3], delay: i32
    },

    Accessories
    {
        world: i32, entity: i32
    },

    SetAccessory
    {
        world: i32, entity: i32, slot: Identifier, stack: Option<StackData>
    },

    AccessoryWhole
    {
        world: i32, entity: i32, slot: Identifier
    },

    SetAccessoryWhole
    {
        world: i32, entity: i32, slot: Identifier, whole: Option<WholeStack>
    },

    Uid
    {
        world: i32, id: i32
    },

    ByUid
    {
        uid: u64
    },
}
