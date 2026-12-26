use crate::{BlockCtx, Entity, EntityInfo, ItemStack, Player, World};
use mod_protocol::abi::{
    BlockPos, EnergyDemand, FaceOverlay, FluidStack, Pose, PoseInput, StateData, UseAction, WholeStack,
};
use mod_protocol::spec::{BlockMethod, EffectMethod, EntityMethod, ItemMethod, TileMethod};

/// only written methods cross into wasm
pub trait BlockBehavior
{
    fn onActivated(&self, _ctx: &mut BlockCtx, _player: Player) -> bool { false }
    fn onClicked(&self, _ctx: &mut BlockCtx, _player: Player) {}
    fn onAdded(&self, _ctx: &mut BlockCtx) {}
    fn onRemoved(&self, _ctx: &mut BlockCtx) {}
    fn onPlaced(&self, _ctx: &mut BlockCtx, _face: i32) {}
    fn onPlacedBy(&self, _ctx: &mut BlockCtx, _entity: Entity) {}
    fn onNeighborChanged(&self, _ctx: &mut BlockCtx, _neighbor: i32) {}
    fn onUpdateTick(&self, _ctx: &mut BlockCtx) {}
    fn onRandomDisplayTick(&self, _ctx: &mut BlockCtx) {}
    fn onEntityCollided(&self, _ctx: &mut BlockCtx, _entity: Entity) {}
    fn onEntityWalking(&self, _ctx: &mut BlockCtx, _entity: Entity) {}
    fn onDestroyedByPlayer(&self, _ctx: &mut BlockCtx) {}
    fn onDestroyedByExplosion(&self, _ctx: &mut BlockCtx) {}
    fn onHarvest(&self, _ctx: &mut BlockCtx, _player: Player) {}
    fn canPlaceAt(&self, _ctx: &mut BlockCtx) -> bool { true }
    fn canStay(&self, _ctx: &mut BlockCtx) -> bool { true }
    fn poweringTo(&self, _ctx: &mut BlockCtx, _direction: i32) -> bool { false }
    fn indirectlyPoweringTo(&self, _ctx: &mut BlockCtx, _direction: i32) -> bool { false }
    fn canProvidePower(&self) -> bool { false }
    fn texture(&self, _face: i32, _meta: i32) -> i32 { 0 }
    fn colorMultiplier(&self, _ctx: &mut BlockCtx) -> u32 { 0xFFFFFF }
    fn faceTexture(&self, _ctx: &mut BlockCtx, _face: i32) -> Option<i32> { None }
    fn textureFor(&self, _face: i32, _state: &StateData) -> Option<String> { None }
    /// 0 means unbreakable and None keeps beta strength
    fn strength(&self, _ctx: &mut BlockCtx, _player: Player) -> Option<f32> { None }
    fn overlay(&self, _ctx: &mut BlockCtx, _face: i32) -> Option<FaceOverlay> { None }
    /// quarter turns per face
    fn faceRotations(&self, _ctx: &mut BlockCtx) -> Option<[u8; 6]> { None }
    /// one bit per face and cached per tick
    fn connections(&self, _ctx: &mut BlockCtx) -> u8 { 0 }
    fn brightness(&self, _ctx: &mut BlockCtx, _base: f32) -> Option<f32> { None }
    fn onBlockEvent(&self, _ctx: &mut BlockCtx, _kind: i32, _data: i32) {}
    fn overridden(&self) -> &'static [&'static str] { unmarked(std::any::type_name::<Self>(), "block_behavior") }
}

/// an empty Done uses up the whole stack
pub enum Use
{
    Pass,
    Done(Option<ItemStack>),
}

pub trait ItemBehavior
{
    fn onRightClick(&self, _world: World, _player: Player, _stack: ItemStack) -> Use { Use::Pass }
    fn onUseOnBlock(&self, _world: World, _player: Player, _stack: ItemStack, _pos: BlockPos, _face: i32) -> Use
    {
        Use::Pass
    }
    fn onHitEntity(&self, _stack: ItemStack, _target: Entity, _attacker: i32) -> bool { true }
    fn onInteractEntity(&self, _stack: ItemStack, _target: Entity) {}
    fn onBlockDestroyed(&self, _stack: ItemStack, _block: i32, _pos: BlockPos, _player: Player) -> bool { true }
    fn icon(&self, _damage: i32) -> i32 { 0 }
    fn strVsBlock(&self, _stack: ItemStack, _block: i32) -> f32 { 1.0 }
    fn canHarvest(&self, _block: i32) -> bool { false }
    fn onCrafted(&self, _stack: ItemStack, _player: Player) {}
    fn useDuration(&self, _stack: ItemStack) -> i32 { 0 }
    /// bow narrows the view
    fn useAction(&self, _stack: ItemStack) -> UseAction { UseAction::None }
    fn onUsingTick(&self, _world: World, _player: Player, _stack: ItemStack, _left: i32) {}
    fn onStoppedUsing(&self, _world: World, _player: Player, _stack: ItemStack, _left: i32) -> Use { Use::Pass }
    fn onUseFinish(&self, _world: World, _player: Player, _stack: ItemStack) -> Use { Use::Pass }
    fn useIcon(&self, _stack: ItemStack, _used: i32) -> Option<i32> { None }
    fn name(&self, _stack: ItemStack) -> Option<String> { None }
    /// needs api 2.3
    fn iconStack(&self, _stack: ItemStack) -> Option<i32> { None }
    fn overridden(&self) -> &'static [&'static str] { unmarked(std::any::type_name::<Self>(), "item_behavior") }
}

pub trait EntityBehavior
{
    fn onTick(&self, _entity: Entity, _info: &EntityInfo) {}
    fn onLivingUpdate(&self, _entity: Entity, _info: &EntityInfo) {}
    fn onInteract(&self, _entity: Entity, _player: Player) -> bool { false }
    /// no value cancels the hit
    fn onHurt(&self, _entity: Entity, _source: Option<i32>, amount: i32) -> Option<i32> { Some(amount) }
    fn onDeath(&self, _entity: Entity, _source: Option<i32>) {}
    fn canSpawn(&self, _entity: Entity, _info: &EntityInfo) -> bool { true }
    fn pose(&self, _input: &PoseInput) -> Pose { Pose::default() }
    /// replaces the template AI
    fn onAi(&self, _entity: Entity, _info: &EntityInfo) {}
    /// false leaves the move to the template
    fn onTravel(&self, _entity: Entity, _info: &EntityInfo, _strafe: f32, _forward: f32) -> bool { false }
    fn overridden(&self) -> &'static [&'static str] { unmarked(std::any::type_name::<Self>(), "entity_behavior") }
}

pub trait TileBehavior
{
    fn onTick(&self, _ctx: &mut BlockCtx) {}
    fn onRemoved(&self, _ctx: &mut BlockCtx) {}
    fn pose(&self, _ctx: &mut BlockCtx, _partial: f32, _ticks: i32) -> Pose { Pose::default() }
    /// returns the leftover count
    fn insertItem(&self, _ctx: &mut BlockCtx, _face: i32, stack: ItemStack, _simulate: bool) -> i32 { stack.count }
    fn extractItem(&self, _ctx: &mut BlockCtx, _face: i32, _max: i32, _simulate: bool) -> Option<ItemStack> { None }
    /// write together with receiveEnergy
    fn energyDemand(&self, _ctx: &mut BlockCtx, _face: i32) -> Option<EnergyDemand> { None }
    fn receiveEnergy(&self, _ctx: &mut BlockCtx, _face: i32, _amount: i64, _simulate: bool) -> i64 { 0 }
    /// write together with drainFluid
    fn fillFluid(&self, _ctx: &mut BlockCtx, _face: i32, _stack: &FluidStack, _simulate: bool) -> i32 { 0 }
    fn drainFluid(&self, _ctx: &mut BlockCtx, _face: i32, _max: i32, _simulate: bool) -> Option<FluidStack> { None }
    /// needs api 2.3 and pays the inputs here
    fn takeOutput(&self, _ctx: &mut BlockCtx, _slot: i32, _count: i32, _player: Player) -> bool { true }
    /// needs api 2.6 and replaces insertItem
    fn insertWhole(&self, _ctx: &mut BlockCtx, _face: i32, whole: WholeStack, _simulate: bool) -> i32 { whole.count }
    /// needs api 2.6 and replaces extractItem
    fn extractWhole(&self, _ctx: &mut BlockCtx, _face: i32, _max: i32, _simulate: bool) -> Option<WholeStack> { None }
    fn overridden(&self) -> &'static [&'static str] { unmarked(std::any::type_name::<Self>(), "tile_behavior") }
}

/// onTick also runs on clients
pub trait EffectBehavior
{
    fn onAdded(&self, _entity: Entity, _level: i32) {}
    fn onTick(&self, _entity: Entity, _level: i32, _ticks: i32) {}
    fn onRemoved(&self, _entity: Entity) {}
    fn overridden(&self) -> &'static [&'static str] { unmarked(std::any::type_name::<Self>(), "effect_behavior") }
}

pub(crate) const BLOCK_METHODS: [(&str, BlockMethod); 29] = [
    ("onActivated", BlockMethod::Activated),
    ("onClicked", BlockMethod::Clicked),
    ("onAdded", BlockMethod::Added),
    ("onRemoved", BlockMethod::Removed),
    ("onPlaced", BlockMethod::Placed),
    ("onPlacedBy", BlockMethod::PlacedBy),
    ("onNeighborChanged", BlockMethod::NeighborChanged),
    ("onUpdateTick", BlockMethod::UpdateTick),
    ("onRandomDisplayTick", BlockMethod::RandomDisplayTick),
    ("onEntityCollided", BlockMethod::EntityCollided),
    ("onEntityWalking", BlockMethod::EntityWalking),
    ("onDestroyedByPlayer", BlockMethod::DestroyedByPlayer),
    ("onDestroyedByExplosion", BlockMethod::DestroyedByExplosion),
    ("onHarvest", BlockMethod::Harvest),
    ("canPlaceAt", BlockMethod::CanPlaceAt),
    ("canStay", BlockMethod::CanStay),
    ("poweringTo", BlockMethod::PoweringTo),
    ("indirectlyPoweringTo", BlockMethod::IndirectlyPoweringTo),
    ("canProvidePower", BlockMethod::CanProvidePower),
    ("texture", BlockMethod::Texture),
    ("colorMultiplier", BlockMethod::ColorMultiplier),
    ("faceTexture", BlockMethod::FaceTexture),
    ("strength", BlockMethod::Strength),
    ("overlay", BlockMethod::Overlay),
    ("faceRotations", BlockMethod::FaceRotation),
    ("connections", BlockMethod::Connections),
    ("brightness", BlockMethod::Brightness),
    ("textureFor", BlockMethod::StateTexture),
    ("onBlockEvent", BlockMethod::BlockEvent),
];

pub(crate) const ITEM_METHODS: [(&str, ItemMethod); 17] = [
    ("onRightClick", ItemMethod::RightClick),
    ("onUseOnBlock", ItemMethod::UseOnBlock),
    ("onHitEntity", ItemMethod::HitEntity),
    ("onInteractEntity", ItemMethod::InteractEntity),
    ("onBlockDestroyed", ItemMethod::BlockDestroyed),
    ("icon", ItemMethod::Icon),
    ("strVsBlock", ItemMethod::StrVsBlock),
    ("canHarvest", ItemMethod::CanHarvest),
    ("onCrafted", ItemMethod::Crafted),
    ("useDuration", ItemMethod::UseDuration),
    ("useAction", ItemMethod::UseAction),
    ("onUsingTick", ItemMethod::UsingTick),
    ("onStoppedUsing", ItemMethod::StoppedUsing),
    ("onUseFinish", ItemMethod::UseFinish),
    ("useIcon", ItemMethod::UseIcon),
    ("name", ItemMethod::Name),
    ("iconStack", ItemMethod::IconStack),
];

pub(crate) const ENTITY_METHODS: [(&str, EntityMethod); 9] = [
    ("onTick", EntityMethod::Tick),
    ("onLivingUpdate", EntityMethod::LivingUpdate),
    ("onInteract", EntityMethod::Interact),
    ("onHurt", EntityMethod::Hurt),
    ("onDeath", EntityMethod::Death),
    ("canSpawn", EntityMethod::CanSpawn),
    ("pose", EntityMethod::Pose),
    ("onAi", EntityMethod::Ai),
    ("onTravel", EntityMethod::Travel),
];

pub(crate) const TILE_METHODS: [(&str, TileMethod); 12] = [
    ("onTick", TileMethod::Tick),
    ("onRemoved", TileMethod::Removed),
    ("pose", TileMethod::Pose),
    ("insertItem", TileMethod::InsertItem),
    ("extractItem", TileMethod::ExtractItem),
    ("energyDemand", TileMethod::Energy),
    ("receiveEnergy", TileMethod::Energy),
    ("fillFluid", TileMethod::Fluid),
    ("drainFluid", TileMethod::Fluid),
    ("takeOutput", TileMethod::TakeOutput),
    ("insertWhole", TileMethod::InsertWhole),
    ("extractWhole", TileMethod::ExtractWhole),
];

pub(crate) const EFFECT_METHODS: [(&str, EffectMethod); 3] =
    [("onAdded", EffectMethod::Added), ("onTick", EffectMethod::Tick), ("onRemoved", EffectMethod::Removed)];

// runs only without the attribute macro
fn unmarked(name: &str, attribute: &str) -> &'static [&'static str]
{
    crate::warn(&format!("{name} has no #[{attribute}] attribute, the game calls none of its methods"));
    &[]
}

pub(crate) fn methods<M: Copy>(names: &[&str], table: &[(&str, M)]) -> Vec<M>
{
    table.iter().filter(|(name, _)| names.contains(name)).map(|(_, method)| *method).collect()
}
