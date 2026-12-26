use crate::{BlockCtx, BlockPos, Entity, EntityField, Identifier, Result, StateData, World, epoch, modId, rt};
use mod_protocol::abi::{HostReply, RegistryRequest};
use std::cell::{Cell, Ref, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

type StateCache = HashMap<(i32, i32), (u32, Option<Rc<StateData>>)>;

thread_local! {
    static STATES: RefCell<StateCache> = RefCell::new(HashMap::new());
}

pub fn stateOf(block: i32, meta: i32) -> Option<Rc<StateData>>
{
    let epoch: u32 = epoch();
    let cached: Option<Option<Rc<StateData>>> = STATES.with(|cache| {
        let cache: Ref<StateCache> = cache.borrow();
        let (at, state): &(u32, Option<Rc<StateData>>) = cache.get(&(block, meta))?;
        (*at == epoch).then(|| state.clone())
    });
    if let Some(state) = cached
    {
        return state;
    }

    let state: Option<Rc<StateData>> =
        crate::reply::expectState(rt::call(RegistryRequest::DescribeState { block, meta })).ok().flatten().map(Rc::new);
    STATES.with(|cache| cache.borrow_mut().insert((block, meta), (epoch, state.clone())));
    state
}

pub struct StateHandle
{
    m_state: StateData,
    m_resolved: Cell<Option<(u32, i32, i32)>>,
}

impl StateHandle
{
    pub fn new(state: StateData) -> StateHandle { StateHandle { m_state: state, m_resolved: Cell::new(None) } }

    pub fn named(name: &str) -> Result<StateHandle>
    {
        Ok(StateHandle::new(StateData::of(Identifier::parseIn(name, &modId())?)))
    }

    pub fn state(&self) -> &StateData { &self.m_state }

    /// valid until the next remap
    pub fn numeric(&self) -> (i32, i32)
    {
        let epoch: u32 = epoch();
        if let Some((at, block, meta)) = self.m_resolved.get()
            && at == epoch
        {
            return (block, meta);
        }

        let (block, meta): (i32, i32) = match rt::call(RegistryRequest::ResolveState { state: self.m_state.clone() })
        {
            HostReply::Size(block, meta) => (block, meta),
            other =>
            {
                crate::warn(&format!("state of {} does not resolve: {other:?}", self.m_state.block));
                (0, 0)
            }
        };
        self.m_resolved.set(Some((epoch, block, meta)));
        (block, meta)
    }

    pub fn matches(&self, block: i32, meta: i32) -> bool { self.numeric() == (block, meta) }

    pub fn block(&self) -> i32 { self.numeric().0 }

    /// notify false skips neighbour updates
    pub fn place(&self, world: World, pos: BlockPos, notify: bool) -> Result<bool>
    {
        let (block, meta): (i32, i32) = self.numeric();
        if notify
        {
            return world.setBlock(pos, block, meta);
        }

        world.setBlockQuiet(pos, block, meta)
    }
}

impl World
{
    pub fn setProperty(self, pos: BlockPos, property: &str, value: impl ToString) -> Result<bool>
    {
        let state: Rc<StateData> = self.stateAt(pos).ok_or("no block state to change")?;
        self.setBlockState(pos, StateData::clone(&state).with(property, value))
    }
}

impl World
{
    /// keeps the tile entity
    pub fn swapState(self, pos: BlockPos, state: &StateHandle) -> Result<bool>
    {
        let (block, meta): (i32, i32) = state.numeric();
        self.swapBlock(pos, block, meta)
    }

    pub fn crack(self, state: &StateHandle, at: [f64; 3], motion: [f64; 3])
    {
        let (block, meta): (i32, i32) = state.numeric();
        self.particle(&format!("blockcrack_{block}_{meta}"), at, motion);
    }
}

impl Entity
{
    pub fn setCarried(self, state: &StateHandle)
    {
        let (block, meta): (i32, i32) = state.numeric();
        self.setField(EntityField::Block, f64::from(block));
        self.setField(EntityField::BlockMeta, f64::from(meta));
    }
}

impl BlockCtx
{
    pub fn dropItems(&self) -> Result<()>
    {
        self.world().dropBlockItems(self.pos(), self.block(), i32::from(self.meta()))
    }

    pub fn breakEffect(&self) -> Result<()>
    {
        self.world().breakEffect(self.pos(), self.block(), i32::from(self.meta()))
    }
}
