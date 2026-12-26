use crate::{ItemRef, RegistryKind, epoch, modId, rt};
use mod_protocol::Identifier;
use mod_protocol::abi::RegistryRequest;
use std::cell::{Ref, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

type NameCache = HashMap<(RegistryKind, i32), (u32, Option<Identifier>)>;
type TagCache = HashMap<RegistryKind, HashMap<String, (u32, Rc<HashSet<Identifier>>)>>;

thread_local! {
    static NAMES: RefCell<NameCache> = RefCell::new(HashMap::new());
    static TAGS: RefCell<TagCache> = RefCell::new(HashMap::new());
}

fn withName<R>(registry: RegistryKind, numeric: i32, read: impl FnOnce(Option<&Identifier>) -> R) -> R
{
    let epoch: u32 = epoch();
    let fresh: bool = NAMES.with(|cache| cache.borrow().get(&(registry, numeric)).is_some_and(|(at, _)| *at == epoch));
    if !fresh
    {
        let name: Option<Identifier> = crate::reply::expectId(rt::call(RegistryRequest::NameOf { registry, numeric }));
        NAMES.with(|cache| cache.borrow_mut().insert((registry, numeric), (epoch, name)));
    }

    NAMES.with(|cache| read(cache.borrow().get(&(registry, numeric)).and_then(|(_, name)| name.as_ref())))
}

pub fn nameWith<R>(registry: RegistryKind, numeric: i32, read: impl FnOnce(Option<&Identifier>) -> R) -> R
{
    withName(registry, numeric, read)
}

/// hidden state pages answer with their block
pub fn nameOf(registry: RegistryKind, numeric: i32) -> Option<Identifier>
{
    withName(registry, numeric, |name| name.cloned())
}

pub fn tagMembers(registry: RegistryKind, tag: &str) -> Rc<HashSet<Identifier>>
{
    let text: &str = tag.trim_start_matches('#');
    let epoch: u32 = epoch();
    let cached: Option<Rc<HashSet<Identifier>>> = TAGS.with(|cache| {
        let cache: Ref<TagCache> = cache.borrow();
        let (at, members): &(u32, Rc<HashSet<Identifier>>) = cache.get(&registry)?.get(text)?;
        (*at == epoch).then(|| Rc::clone(members))
    });
    if let Some(members) = cached
    {
        return members;
    }

    let members: Rc<HashSet<Identifier>> = match Identifier::parseIn(text, &modId())
    {
        Ok(tag) => Rc::new(crate::tagValues(registry, &tag.to_string()).into_iter().collect()),
        Err(_) => Rc::default(),
    };
    TAGS.with(|cache| {
        cache.borrow_mut().entry(registry).or_default().insert(text.to_owned(), (epoch, Rc::clone(&members)))
    });
    members
}

fn matches(id: &Identifier, name: &str) -> bool
{
    match name.split_once(':')
    {
        Some((namespace, path)) => id.namespace() == namespace && id.path() == path,
        None => id.path() == name && crate::MOD_ID.with(|own| id.namespace() == own.borrow().as_str()),
    }
}

pub fn named(registry: RegistryKind, numeric: i32, name: &str) -> bool
{
    withName(registry, numeric, |own| own.is_some_and(|own| matches(own, name)))
}

pub fn tagged(registry: RegistryKind, numeric: i32, tag: &str) -> bool
{
    let members: Rc<HashSet<Identifier>> = tagMembers(registry, tag);
    withName(registry, numeric, |name| name.is_some_and(|name| members.contains(name)))
}

pub fn blockIs(block: i32, name: &str) -> bool { named(RegistryKind::Block, block, name) }

pub fn blockTagged(block: i32, tag: &str) -> bool { tagged(RegistryKind::Block, block, tag) }

impl ItemRef
{
    pub fn tagged(&self, tag: &str) -> bool
    {
        match self
        {
            ItemRef::Named(name) => tagMembers(RegistryKind::Item, tag).contains(name),
            ItemRef::Numeric(numeric) => tagged(RegistryKind::Item, *numeric, tag),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BlockRef
{
    Named(Identifier),
    Numeric(i32),
}

impl BlockRef
{
    pub fn id(&self) -> crate::Result<i32>
    {
        match self
        {
            BlockRef::Named(id) => crate::resolve(RegistryKind::Block, id),
            BlockRef::Numeric(numeric) => Ok(*numeric),
        }
    }
}

impl From<i32> for BlockRef
{
    fn from(numeric: i32) -> BlockRef { BlockRef::Numeric(numeric) }
}

impl From<&str> for BlockRef
{
    fn from(name: &str) -> BlockRef
    {
        match Identifier::parseIn(name, &modId())
        {
            Ok(id) => BlockRef::Named(id),

            Err(error) =>
            {
                crate::warn(&format!("block name '{name}' is not an identifier, using air: {error}"));
                BlockRef::Named(Identifier::minecraft("air"))
            }
        }
    }
}

impl From<Identifier> for BlockRef
{
    fn from(id: Identifier) -> BlockRef { BlockRef::Named(id) }
}

impl From<&crate::StateHandle> for BlockRef
{
    fn from(state: &crate::StateHandle) -> BlockRef { BlockRef::Numeric(state.numeric().0) }
}
