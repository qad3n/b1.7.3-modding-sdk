use crate::rt::call;
use crate::world::{Entity, Player};
use crate::{IntoName, ItemStack, Result, expectBool, expectUnit, ownIdentifier};
use mod_protocol::Identifier;
use mod_protocol::abi::{ContentRequest, EntityRequest, HostReply, PlayerRequest, StackData, WholeStack, Worn};
use mod_protocol::spec::AccessorySlotSpec;

pub struct Accessories;

impl Accessories
{
    pub fn register(&self, name: &str, tag: &str, icon: Option<&str>) -> Result<crate::refs::SlotRef>
    {
        let spec: AccessorySlotSpec =
            AccessorySlotSpec { tag: ownIdentifier(tag.trim_start_matches('#'))?, icon: icon.map(str::to_owned) };
        crate::register::registered(name, |id| ContentRequest::RegisterAccessorySlot { name: id.clone(), spec })
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct WornStack
{
    pub slot: Identifier,
    pub icon: Option<String>,
    pub stack: Option<ItemStack>,
}

impl Entity
{
    pub fn accessories(self) -> Vec<WornStack>
    {
        let worn: Vec<Worn> = match call(EntityRequest::Accessories { world: self.world.dimension, entity: self.id })
        {
            HostReply::Accessories(worn) => worn,
            _ => Vec::new(),
        };

        worn.into_iter()
            .map(|worn| WornStack { slot: worn.slot, icon: worn.icon, stack: worn.stack.map(ItemStack::fromRaw) })
            .collect()
    }

    pub fn setAccessory(self, slot: impl IntoName, stack: Option<ItemStack>) -> Result<()>
    {
        let stack: Option<StackData> = stack.map(|stack| stack.raw()).transpose()?;
        let call: EntityRequest =
            EntityRequest::SetAccessory { world: self.world.dimension, entity: self.id, slot: slot.intoName()?, stack };
        expectUnit(crate::rt::call(call))
    }

    /// needs api 2.6
    pub fn accessoryWhole(self, slot: impl IntoName) -> Result<Option<WholeStack>>
    {
        let call: EntityRequest =
            EntityRequest::AccessoryWhole { world: self.world.dimension, entity: self.id, slot: slot.intoName()? };
        crate::reply::expectWhole(crate::rt::call(call))
    }

    /// needs api 2.6
    pub fn setAccessoryWhole(self, slot: impl IntoName, whole: Option<WholeStack>) -> Result<()>
    {
        let slot: Identifier = slot.intoName()?;
        let call: EntityRequest =
            EntityRequest::SetAccessoryWhole { world: self.world.dimension, entity: self.id, slot, whole };
        expectUnit(crate::rt::call(call))
    }
}

impl Player
{
    /// false when the slot refuses the cursor stack
    pub fn swapAccessory(self, slot: impl IntoName) -> bool
    {
        let Ok(slot) = slot.intoName()
        else
        {
            return false;
        };

        expectBool(crate::rt::logged(call(PlayerRequest::SwapAccessory { player: self.id, slot }))).unwrap_or(false)
    }
}
