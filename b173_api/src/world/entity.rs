use super::{World, encodeStored};
use crate::rt::{call, fire};
use crate::{
    IntoName, ItemStack, Result, expectBool, expectDouble, expectEntity, expectInt, expectStack, expectUnit, fetchData,
};
use mod_protocol::Identifier;
use mod_protocol::abi::{
    BlockPos, EntityField, EntityInfo, EntityRequest, HostReply, InventoryRequest, ModifierOperation, StoredRequest,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const GENERIC_DAMAGE: &str = "minecraft:generic";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entity
{
    pub world: World,
    pub id: i32,
}

/// store this and never the entity id
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EntityUid(pub u64);

impl EntityUid
{
    pub fn find(self) -> Option<EntityInfo> { expectEntity(call(EntityRequest::ByUid { uid: self.0 })) }
}

impl Entity
{
    pub fn info(self) -> Option<EntityInfo> { self.world.entity(self.id) }

    /// needs api 2.10 and empty until synced
    pub fn uid(self) -> Option<EntityUid>
    {
        match call(EntityRequest::Uid { world: self.world.dimension, id: self.id })
        {
            HostReply::Uid(uid) => uid.map(EntityUid),
            _ => None,
        }
    }

    pub fn setPosition(self, pos: [f64; 3]) -> Result<()>
    {
        expectUnit(call(EntityRequest::MoveEntity {
            world: self.world.dimension,
            id: self.id,
            pos: Some(pos),
            motion: None,
            rotation: None,
        }))
    }

    pub fn setMotion(self, motion: [f64; 3]) -> Result<()>
    {
        expectUnit(call(EntityRequest::MoveEntity {
            world: self.world.dimension,
            id: self.id,
            pos: None,
            motion: Some(motion),
            rotation: None,
        }))
    }

    /// like Entity.moveFlying
    pub fn accelerate(self, strafe: f32, forward: f32, factor: f32) -> Result<()>
    {
        expectUnit(call(EntityRequest::Accelerate {
            world: self.world.dimension,
            id: self.id,
            strafe,
            forward,
            factor,
        }))
    }

    /// like Entity.moveEntity
    pub fn step(self, motion: [f64; 3]) -> Result<()>
    {
        expectUnit(call(EntityRequest::Step { world: self.world.dimension, id: self.id, motion }))
    }

    pub fn animateWalk(self) -> Result<()>
    {
        expectUnit(call(EntityRequest::AnimateWalk { world: self.world.dimension, id: self.id }))
    }

    pub fn damage(self, amount: i32, source: Option<i32>) -> bool
    {
        self.damageAs(amount, source, GENERIC_DAMAGE).unwrap_or(false)
    }

    pub fn setModifier(
        self,
        attribute: impl IntoName,
        modifier: &str,
        amount: f64,
        operation: ModifierOperation,
    ) -> Result<()>
    {
        expectUnit(call(EntityRequest::SetModifier {
            world: self.world.dimension,
            id: self.id,
            attribute: attribute.vanillaName()?,
            modifier: Identifier::parse(modifier)?,
            amount,
            operation,
        }))
    }

    pub fn removeModifier(self, attribute: impl IntoName, modifier: &str) -> Result<()>
    {
        expectUnit(call(EntityRequest::RemoveModifier {
            world: self.world.dimension,
            id: self.id,
            attribute: attribute.vanillaName()?,
            modifier: Identifier::parse(modifier)?,
        }))
    }

    pub fn attribute(self, attribute: impl IntoName) -> Result<f64>
    {
        let attribute: Identifier = attribute.vanillaName()?;
        expectDouble(call(EntityRequest::AttributeValue { world: self.world.dimension, id: self.id, attribute }))
    }

    /// level 0 is the first level
    pub fn addEffect(self, effect: impl IntoName, level: i32, ticks: i32) -> Result<()>
    {
        let effect: Identifier = effect.vanillaName()?;
        expectUnit(call(EntityRequest::AddEffect { world: self.world.dimension, id: self.id, effect, level, ticks }))
    }

    pub fn removeEffect(self, effect: impl IntoName) -> Result<()>
    {
        let effect: Identifier = effect.vanillaName()?;
        expectUnit(call(EntityRequest::RemoveEffect { world: self.world.dimension, id: self.id, effect }))
    }

    pub fn effectLevel(self, effect: impl IntoName) -> Option<i32>
    {
        let effect: Identifier = effect.vanillaName().ok()?;
        expectInt(call(EntityRequest::EffectLevel { world: self.world.dimension, id: self.id, effect }))
            .ok()
            .filter(|level| *level >= 0)
    }

    pub fn damageAs(self, amount: i32, source: Option<i32>, kind: impl IntoName) -> Result<bool>
    {
        let kind: Identifier = kind.vanillaName()?;
        expectBool(call(EntityRequest::DamageEntityAs {
            world: self.world.dimension,
            id: self.id,
            source,
            amount,
            kind,
        }))
    }

    pub fn kill(self) { fire(EntityRequest::KillEntity { world: self.world.dimension, id: self.id }); }

    pub fn itemStack(self) -> Option<ItemStack>
    {
        expectStack(call(EntityRequest::ItemEntityStack { world: self.world.dimension, id: self.id }))
            .ok()
            .flatten()
            .map(ItemStack::fromRaw)
    }

    pub fn inventorySize(self) -> i32
    {
        expectInt(call(InventoryRequest::EntityInventorySize { world: self.world.dimension, id: self.id })).unwrap_or(0)
    }

    pub fn slot(self, slot: i32) -> Option<ItemStack>
    {
        expectStack(call(InventoryRequest::EntitySlot { world: self.world.dimension, id: self.id, slot }))
            .ok()
            .flatten()
            .map(ItemStack::fromRaw)
    }

    pub fn setSlot(self, slot: i32, stack: Option<&ItemStack>) -> Result<()>
    {
        let stack: Option<mod_protocol::abi::StackData> = stack.map(ItemStack::raw).transpose()?;
        expectUnit(call(InventoryRequest::SetEntitySlot { world: self.world.dimension, id: self.id, slot, stack }))
    }

    /// an empty stack removes the entity
    pub fn setItemStack(self, stack: &ItemStack) -> Result<()>
    {
        let stack: mod_protocol::abi::StackData = stack.raw()?;
        expectUnit(call(EntityRequest::SetItemStack { world: self.world.dimension, id: self.id, stack }))
    }

    pub fn synced<T: DeserializeOwned + Default>(self) -> T
    {
        fetchData(call(StoredRequest::SyncedData { world: self.world.dimension, id: self.id }))
    }

    pub fn setSynced<T: Serialize>(self, value: &T) -> Result<()>
    {
        expectUnit(call(StoredRequest::SetSyncedData {
            world: self.world.dimension,
            id: self.id,
            data: encodeStored(value),
        }))
    }

    pub fn field(self, field: EntityField) -> f64
    {
        match call(EntityRequest::EntityField { world: self.world.dimension, id: self.id, field })
        {
            HostReply::Float(value) => value as f64,
            HostReply::Bool(flag) => f64::from(u8::from(flag)),
            _ => 0.0,
        }
    }

    pub fn flag(self, field: EntityField) -> bool { self.field(field) > 0.0 }

    pub fn mount(self, vehicle: Option<i32>) -> Result<()>
    {
        expectUnit(call(EntityRequest::Mount { world: self.world.dimension, id: self.id, vehicle }))
    }

    pub fn riding(self) -> Option<i32> { Some(self.field(EntityField::RidingId) as i32).filter(|id| *id >= 0) }

    pub fn rider(self) -> Option<i32> { Some(self.field(EntityField::RiderId) as i32).filter(|id| *id >= 0) }

    pub fn setField(self, field: EntityField, value: f64)
    {
        fire(EntityRequest::SetEntityField { world: self.world.dimension, id: self.id, field, value });
    }

    pub fn walkTo(self, pos: BlockPos, speed: f32)
    {
        fire(EntityRequest::MoveTowards { world: self.world.dimension, id: self.id, pos, speed });
    }

    pub fn data<T: DeserializeOwned + Default>(self) -> T
    {
        fetchData(call(StoredRequest::EntityData { world: self.world.dimension, id: self.id }))
    }

    pub fn setData<T: Serialize>(self, value: &T) -> Result<()>
    {
        expectUnit(call(StoredRequest::SetEntityData {
            world: self.world.dimension,
            id: self.id,
            data: encodeStored(value),
        }))
    }
}
