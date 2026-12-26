use crate::rt::call;
use crate::world::Entity;
use crate::{Result, expectBytes, expectUnit};
use mod_protocol::abi::StoredRequest;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::marker::PhantomData;

pub struct EntityState<T>
{
    m_key: &'static str,
    m_saved: bool,
    m_kept: bool,
    m_kind: PhantomData<fn() -> T>,
}

impl<T> EntityState<T>
{
    pub const fn new(key: &'static str) -> Self
    {
        EntityState { m_key: key, m_saved: false, m_kept: false, m_kind: PhantomData }
    }

    pub const fn saved(self) -> Self { EntityState { m_saved: true, ..self } }

    pub const fn kept(self) -> Self { EntityState { m_saved: true, m_kept: true, ..self } }
}

impl<T: Serialize + DeserializeOwned + Default> EntityState<T>
{
    pub fn get(&self, entity: Entity) -> T { self.find(entity).unwrap_or_default() }

    pub fn find(&self, entity: Entity) -> Option<T>
    {
        let call: StoredRequest = StoredRequest::EntityValue {
            world: entity.world.dimension,
            id: entity.id,
            key: self.m_key.to_owned(),
            saved: self.m_saved,
        };
        let warn = |error: crate::Error| crate::warn(&format!("entity value {}: {error}", self.m_key));
        let bytes: Vec<u8> = expectBytes(crate::rt::call(call)).map_err(warn).ok()?;
        if bytes.is_empty()
        {
            return None;
        }

        mod_protocol::wire::decodeStored(&bytes).map_err(|error| warn(error.into())).ok()
    }

    pub fn set(&self, entity: Entity, value: &T) -> Result<()>
    {
        self.write(entity, mod_protocol::wire::encodeStored(value))
    }

    pub fn update(&self, entity: Entity, change: impl FnOnce(&mut T)) -> Result<()>
    {
        let mut value: T = self.get(entity);
        change(&mut value);
        self.set(entity, &value)
    }

    pub fn clear(&self, entity: Entity) -> Result<()> { self.write(entity, Vec::new()) }

    fn write(&self, entity: Entity, data: Vec<u8>) -> Result<()>
    {
        expectUnit(call(StoredRequest::SetEntityValue {
            world: entity.world.dimension,
            id: entity.id,
            key: self.m_key.to_owned(),
            saved: self.m_saved,
            kept: self.m_kept,
            data,
        }))
    }
}
