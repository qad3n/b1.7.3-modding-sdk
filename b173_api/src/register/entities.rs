use crate::behavior::{self, EntityBehavior, TileBehavior};
use crate::refs::{EntityRef, IntoName, TileRef};
use crate::rt::call;
use crate::{Result, dispatch, expectUnit};
use mod_protocol::abi::ContentRequest;
use mod_protocol::spec::{Behavior, EntityMethod, EntitySpec, TileEntitySpec, TileMethod};
use std::rc::Rc;

pub struct Entities;

impl Entities
{
    pub fn register(&self, name: &str, spec: EntitySpec, behavior: Option<Rc<dyn EntityBehavior>>)
    -> Result<EntityRef>
    {
        let mut spec: EntitySpec = spec;

        if let Some(behavior) = behavior
        {
            let methods: Vec<EntityMethod> = behavior::methods(behavior.overridden(), &behavior::ENTITY_METHODS);
            spec.behavior = Some(Behavior { handle: dispatch::addEntity(behavior), methods });
        }

        super::content::registered(name, |id| ContentRequest::RegisterEntity { name: id.to_string(), spec })
    }
}

pub struct TileEntities;

impl TileEntities
{
    pub fn register(&self, name: &str, spec: TileEntitySpec, behavior: Option<Rc<dyn TileBehavior>>)
    -> Result<TileRef>
    {
        let mut spec: TileEntitySpec = spec;

        if let Some(behavior) = behavior
        {
            let methods: Vec<TileMethod> = behavior::methods(behavior.overridden(), &behavior::TILE_METHODS);
            spec.behavior = Some(Behavior { handle: dispatch::addTile(behavior), methods });
        }

        super::content::registered(name, |id| ContentRequest::RegisterTileEntity { name: id.to_string(), spec })
    }

    /// needs api 2.4 and only reaches open screens
    pub fn screenSynced(&self, tile: impl IntoName) -> Result<()>
    {
        expectUnit(call(ContentRequest::TileScreenSync { tile: tile.intoName()? }))
    }

    pub fn stackLimit(&self, tile: impl IntoName, limit: i32) -> Result<()>
    {
        expectUnit(call(ContentRequest::TileStackLimit { tile: tile.intoName()?, limit }))
    }

    pub fn model(&self, tile: impl IntoName, model: crate::EntityModelSpec) -> Result<()>
    {
        expectUnit(call(ContentRequest::TileModel { tile: tile.intoName()?, model }))
    }
}
