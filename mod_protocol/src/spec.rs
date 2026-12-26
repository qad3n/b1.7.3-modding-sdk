use crate::Identifier;
use crate::identifier::IdentifierError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ToolClass
{
    Pickaxe,
    Axe,
    Shovel,
    Sword,
    Hoe,
    Shears,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ToolSpec
{
    pub class: ToolClass,
    #[serde(default)]
    pub level: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct StackSpec
{
    pub item: Identifier,
    #[serde(default = "one")]
    pub count: i32,
    #[serde(default)]
    pub meta: i32,
}

fn one() -> i32 { 1 }

fn oneF() -> f32 { 1.0 }

impl StackSpec
{
    pub fn of(item: Identifier, count: i32) -> StackSpec { StackSpec { item, count, meta: 0 } }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct DropSpec
{
    pub item: Identifier,
    /// a fixed count or an inclusive range
    #[serde(default = "oneCount")]
    pub count: Vec<i32>,
    #[serde(default)]
    pub meta: i32,
    #[serde(default = "oneF")]
    pub chance: f32,
}

fn oneCount() -> Vec<i32> { vec![1] }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct FaceTextures
{
    pub top: Option<String>,
    pub bottom: Option<String>,
    pub side: Option<String>,
    pub front: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Flammability
{
    pub encouragement: i32,
    pub flammability: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Cuboid
{
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub texture: Option<String>,
    #[serde(default)]
    pub metas: Vec<i32>,
    /// face 2 to 5 whose neighbour must connect
    #[serde(default)]
    pub connect: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BedFaces
{
    pub top_head: String,
    pub top_foot: String,
    pub side_head: String,
    pub side_foot: String,
    pub end_head: String,
    pub end_foot: String,
    pub bottom: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BlockModelSpec
{
    /// 1 is crossed sprites and 2 is torches
    pub render_type: Option<i32>,
    pub cuboids: Vec<Cuboid>,
    pub translucent: bool,
    pub connects_to: Vec<Identifier>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum BlockMethod
{
    Activated,
    Clicked,
    Added,
    Removed,
    Placed,
    PlacedBy,
    NeighborChanged,
    UpdateTick,
    RandomDisplayTick,
    EntityCollided,
    EntityWalking,
    DestroyedByPlayer,
    DestroyedByExplosion,
    Harvest,
    CanPlaceAt,
    CanStay,
    PoweringTo,
    IndirectlyPoweringTo,
    CanProvidePower,
    Texture,
    ColorMultiplier,
    FaceTexture,
    Strength,
    Overlay,
    FaceRotation,
    Connections,
    Brightness,
    StateTexture,
    BlockEvent,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ItemMethod
{
    RightClick,
    UseOnBlock,
    HitEntity,
    InteractEntity,
    BlockDestroyed,
    Icon,
    StrVsBlock,
    CanHarvest,
    Crafted,
    UseDuration,
    UseAction,
    UsingTick,
    StoppedUsing,
    UseFinish,
    UseIcon,
    Name,
    IconStack,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum EntityMethod
{
    Tick,
    LivingUpdate,
    Interact,
    Hurt,
    Death,
    CanSpawn,
    Pose,
    Ai,
    Travel,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum TileMethod
{
    Tick,
    Removed,
    Pose,
    InsertItem,
    ExtractItem,
    Energy,
    Fluid,
    TakeOutput,
    InsertWhole,
    ExtractWhole,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum EffectMethod
{
    Added,
    Tick,
    Removed,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Behavior<M>
{
    pub handle: u32,
    pub methods: Vec<M>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct PropertySpec
{
    pub name: String,
    pub values: Vec<String>,
}

impl PropertySpec
{
    pub fn new(name: &str, values: &[&str]) -> PropertySpec
    {
        PropertySpec { name: name.to_owned(), values: values.iter().map(|value| (*value).to_owned()).collect() }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct StateVariantSpec
{
    pub when: BTreeMap<String, String>,
    pub texture: Option<String>,
    pub textures: Option<FaceTextures>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BlockStatesSpec
{
    pub properties: Vec<PropertySpec>,
    /// absent properties take their first value
    pub default: BTreeMap<String, String>,
    pub variants: Vec<StateVariantSpec>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct BlockModifySpec
{
    pub target: Identifier,
    #[serde(default)]
    pub hardness: Option<f32>,
    #[serde(default)]
    pub resistance: Option<f32>,
    #[serde(default)]
    pub light: Option<f32>,
    #[serde(default)]
    pub opacity: Option<i32>,
    #[serde(default)]
    pub slipperiness: Option<f32>,
    #[serde(default)]
    pub flammability: Option<Flammability>,
    #[serde(default)]
    pub tool: Option<ToolSpec>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BlockSpec
{
    pub template: Option<Identifier>,
    pub material: Option<String>,
    pub hardness: Option<f32>,
    pub resistance: Option<f32>,
    pub light: Option<f32>,
    pub opacity: Option<i32>,
    pub texture: Option<String>,
    pub textures: Option<FaceTextures>,
    pub color: Option<u32>,
    pub sound: Option<String>,
    pub name: Option<String>,
    pub tool: Option<ToolSpec>,
    pub drops: Option<Vec<DropSpec>>,
    pub tick_randomly: Option<bool>,
    pub tile_entity: Option<Identifier>,
    pub fuel: Option<i32>,
    pub flammability: Option<Flammability>,
    pub replaceable: Option<bool>,
    pub ladder: Option<bool>,
    pub redstone_connect: Option<bool>,
    pub solid_sides: Option<bool>,
    pub model: Option<BlockModelSpec>,
    pub vanilla_fallback: Option<Identifier>,
    pub item: Option<ItemSpec>,
    pub tags: Vec<Identifier>,
    pub behavior: Option<Behavior<BlockMethod>>,
    /// vanilla is 0.6 and ice 0.98
    pub slipperiness: Option<f32>,
    /// empty lets entities pass
    pub collision: Option<Vec<Cuboid>>,
    pub bed: Option<BedFaces>,
    pub leaves: Option<bool>,
    pub sustains_leaves: Option<bool>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct FoodSpec
{
    pub heal: i32,
    #[serde(default)]
    pub wolf_food: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ArmorSlot
{
    Head,
    Chest,
    Legs,
    Feet,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ArmorSpec
{
    pub slot: ArmorSlot,
    pub protection: i32,
    pub durability: i32,
    pub texture: String,
    #[serde(default)]
    pub color: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ItemToolSpec
{
    pub class: ToolClass,
    pub level: i32,
    #[serde(default = "oneF")]
    pub speed: f32,
    #[serde(default)]
    pub damage: i32,
    #[serde(default)]
    pub durability: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ItemSpec
{
    pub template: Option<Identifier>,
    pub texture: Option<String>,
    pub name: Option<String>,
    pub max_stack: Option<i32>,
    pub max_damage: Option<i32>,
    pub full3d: Option<bool>,
    pub food: Option<FoodSpec>,
    pub tool: Option<ItemToolSpec>,
    pub armor: Option<ArmorSpec>,
    pub container_item: Option<Identifier>,
    pub fuel: Option<i32>,
    pub places: Option<Identifier>,
    pub vanilla_fallback: Option<Identifier>,
    pub tags: Vec<Identifier>,
    pub behavior: Option<Behavior<ItemMethod>>,
    pub color: Option<u32>,
    pub record: Option<RecordSpec>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct RecordSpec
{
    /// mod sounds play as `<modid>.record.<name>`
    pub sound: String,
    pub title: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum CreatureKind
{
    Monster,
    Creature,
    Water,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct SpawnSpec
{
    pub kind: CreatureKind,
    pub weight: i32,
    #[serde(default)]
    pub biomes: Vec<Identifier>,
}

/// a weight of 0 removes the entity
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct SpawnModifySpec
{
    pub entity: Identifier,
    pub spawn: SpawnSpec,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ModelBox
{
    pub origin: [f32; 3],
    pub size: [i32; 3],
    pub inflate: f32,
    pub uv: Option<[i32; 2]>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ModelPart
{
    pub name: String,
    pub parent: Option<String>,
    pub uv: [i32; 2],
    pub mirror: bool,
    pub pivot: [f32; 3],
    pub rotation: [f32; 3],
    pub boxes: Vec<ModelBox>,
    pub texture_size: Option<[i32; 2]>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EntityModelSpec
{
    pub texture_size: [i32; 2],
    pub parts: Vec<ModelPart>,
    pub shadow: f32,
}

impl Default for EntityModelSpec
{
    fn default() -> EntityModelSpec { EntityModelSpec { texture_size: [64, 32], parts: Vec::new(), shadow: 0.5 } }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct EntitySpec
{
    pub template: Option<Identifier>,
    pub texture: Option<String>,
    pub size: Option<[f32; 2]>,
    pub health: Option<i32>,
    pub speed: Option<f32>,
    pub tracking_range: Option<i32>,
    pub update_frequency: Option<i32>,
    pub send_velocity: Option<bool>,
    pub spawn: Option<SpawnSpec>,
    pub drops: Option<Vec<DropSpec>>,
    pub name: Option<String>,
    pub vanilla_fallback: Option<Identifier>,
    pub behavior: Option<Behavior<EntityMethod>>,
    pub model: Option<EntityModelSpec>,
    pub sounds: Option<EntitySounds>,
    pub fire_immune: bool,
    pub persistent: bool,
    pub immovable: bool,
}

/// absent keeps the template and empty is silent
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct EntitySounds
{
    pub living: Option<String>,
    pub hurt: Option<String>,
    pub death: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TileEntitySpec
{
    pub inventory: i32,
    pub ticks: bool,
    pub sync: bool,
    pub behavior: Option<Behavior<TileMethod>>,
    pub energy: Option<EnergyBufferSpec>,
    pub tank: Option<TankSpec>,
}

/// thousandths of a bucket
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct TankSpec
{
    pub capacity: i32,
    /// empty takes any fluid
    pub accepts: Vec<String>,
    /// one bit per face
    pub input_faces: u8,
    /// one bit per face
    pub output_faces: u8,
}

impl Default for TankSpec
{
    fn default() -> TankSpec
    {
        TankSpec {
            capacity: 0,
            accepts: Vec::new(),
            input_faces: EnergyBufferSpec::ALL_FACES,
            output_faces: EnergyBufferSpec::ALL_FACES,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EnergyBufferSpec
{
    pub kind: String,
    pub capacity: i64,
    pub input: i64,
    pub output: i64,
    /// one bit per face
    pub input_faces: u8,
    /// one bit per face
    pub output_faces: u8,
}

impl EnergyBufferSpec
{
    pub const ALL_FACES: u8 = 0b11_1111;
}

impl Default for EnergyBufferSpec
{
    fn default() -> EnergyBufferSpec
    {
        EnergyBufferSpec {
            kind: String::new(),
            capacity: 0,
            input: 0,
            output: 0,
            input_faces: EnergyBufferSpec::ALL_FACES,
            output_faces: EnergyBufferSpec::ALL_FACES,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ShapedSpec
{
    pub pattern: Vec<String>,
    pub key: BTreeMap<String, StackSpec>,
    pub result: StackSpec,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ShapelessSpec
{
    pub ingredients: Vec<StackSpec>,
    pub result: StackSpec,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct SmeltingSpec
{
    pub input: Identifier,
    pub result: StackSpec,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct FuelSpec
{
    pub item: Identifier,
    pub ticks: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RecipeSpec
{
    Shaped(ShapedSpec),
    Shapeless(ShapelessSpec),
    Smelting(SmeltingSpec),
    Fuel(FuelSpec),
    ShapedTagged(ShapedTaggedSpec),
    ShapelessTagged(ShapelessTaggedSpec),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct IngredientSpec
{
    pub item: Option<Identifier>,
    pub tag: Option<Identifier>,
    pub meta: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ShapedTaggedSpec
{
    pub pattern: Vec<String>,
    pub key: BTreeMap<String, IngredientSpec>,
    pub result: StackSpec,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ShapelessTaggedSpec
{
    pub ingredients: Vec<IngredientSpec>,
    pub result: StackSpec,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TagSpec
{
    pub replace: bool,
    pub values: Vec<TagValue>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum TagRef
{
    Id(Identifier),
    Tag(Identifier),
}

impl TagRef
{
    /// a leading # names another tag
    pub fn parse(text: &str) -> Result<TagRef, IdentifierError>
    {
        match text.strip_prefix('#')
        {
            Some(tag) => Identifier::parse(tag).map(TagRef::Tag),
            None => Identifier::parse(text).map(TagRef::Id),
        }
    }
}

/// missing optional entries are skipped
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(deny_unknown_fields)]
pub struct TagEntry
{
    pub target: TagRef,
    pub required: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(untagged)]
pub enum TagValue
{
    Plain(String),
    Entry
    {
        id: String,
        #[serde(default = "required")]
        required: bool,
    },
}

impl TagValue
{
    pub fn entry(&self) -> Result<TagEntry, IdentifierError>
    {
        match self
        {
            TagValue::Plain(text) => Ok(TagEntry { target: TagRef::parse(text)?, required: true }),
            TagValue::Entry { id, required } => Ok(TagEntry { target: TagRef::parse(id)?, required: *required }),
        }
    }
}

fn required() -> bool { true }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum WorldgenKind
{
    Ore,
    Plant,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct WorldgenSpec
{
    #[serde(rename = "type")]
    pub kind: WorldgenKind,
    pub block: Identifier,
    #[serde(default = "overworld")]
    pub dimension: Identifier,
    #[serde(default = "defaultVein")]
    pub vein_size: i32,
    #[serde(default = "one")]
    pub per_chunk: i32,
    #[serde(default = "defaultHeight")]
    pub y: [i32; 2],
    #[serde(default)]
    pub replaces: Option<Identifier>,
    #[serde(default)]
    pub biomes: Vec<Identifier>,
}

fn overworld() -> Identifier { Identifier::minecraft("overworld") }

fn defaultVein() -> i32 { 8 }

fn defaultHeight() -> [i32; 2] { [0, 64] }

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn blockSpecSurvivesPostcard()
    {
        let spec: BlockSpec = BlockSpec {
            template: Some(Identifier::minecraft("stone")),
            hardness: Some(3.0),
            tool: Some(ToolSpec { class: ToolClass::Pickaxe, level: 2 }),
            behavior: Some(Behavior { handle: 4, methods: vec![BlockMethod::Activated] }),
            ..BlockSpec::default()
        };
        let bytes: Vec<u8> = crate::wire::encode(&spec);
        let back: BlockSpec = crate::wire::decode(&bytes).expect("decodes");
        assert_eq!(spec, back);
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct LootSpec
{
    pub replace: bool,
    pub entries: Vec<LootEntrySpec>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct LootEntrySpec
{
    pub item: Identifier,
    #[serde(default)]
    pub meta: i32,
    #[serde(default = "one")]
    pub count: i32,
    #[serde(default)]
    pub max: Option<i32>,
    #[serde(default = "always")]
    pub chance: f32,
    #[serde(default)]
    pub player: bool,
    #[serde(default)]
    pub block_meta: Option<i32>,
}

fn always() -> f32 { 1.0 }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum FluidStyle
{
    Water,
    Lava,
}

/// unset numbers follow the style
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct FluidSpec
{
    pub style: FluidStyle,
    pub flowing: Identifier,
    pub still: Identifier,
    #[serde(default)]
    pub bucket: Option<Identifier>,
    #[serde(default)]
    pub tick_rate: Option<i32>,
    #[serde(default)]
    pub decay: Option<i32>,
    #[serde(default)]
    pub nether_decay: Option<i32>,
    #[serde(default)]
    pub infinite: Option<bool>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct AttachmentSpec
{
    pub saved: bool,
    pub synced: bool,
    pub kept: bool,
}

/// kinds without worth never convert
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct EnergySpec
{
    pub worth: i64,
    pub label: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct EffectSpec
{
    pub color: u32,
    pub beneficial: bool,
    pub icon: Option<String>,
    pub modifiers: Vec<EffectModifierSpec>,
    pub interval: i32,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct EffectModifierSpec
{
    pub attribute: Identifier,
    pub amount: f64,
    pub operation: crate::abi::ModifierOperation,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct DamageTypeSpec
{
    /// the game never shows this message
    #[serde(default)]
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ParticleSpec
{
    pub base: String,
    #[serde(default)]
    pub color: Option<u32>,
    #[serde(default)]
    pub scale: Option<f32>,
    #[serde(default)]
    pub lifetime: Option<i32>,
    #[serde(default)]
    pub gravity: Option<f32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct AchievementSpec
{
    pub title: String,
    pub description: String,
    pub icon: Identifier,
    #[serde(default)]
    pub parent: Option<Identifier>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum StatFormat
{
    #[default]
    Number,
    Time,
    Distance,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct StatSpec
{
    pub title: String,
    #[serde(default)]
    pub format: StatFormat,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct AttributeSpec
{
    pub default: f64,
    pub min: f64,
    pub max: f64,
}

impl Default for AttributeSpec
{
    fn default() -> AttributeSpec { AttributeSpec { default: 0.0, min: f64::MIN, max: f64::MAX } }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum GameRuleCategory
{
    Player,
    Mobs,
    Spawning,
    Drops,
    Updates,
    Chat,
    #[default]
    Misc,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct GameRuleSpec
{
    pub default: crate::abi::GameRuleValue,
    pub category: GameRuleCategory,
    pub min: i32,
    pub max: i32,
}

impl Default for GameRuleSpec
{
    fn default() -> GameRuleSpec
    {
        GameRuleSpec {
            default: crate::abi::GameRuleValue::Bool(false),
            category: GameRuleCategory::Misc,
            min: i32::MIN,
            max: i32::MAX,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MachineSpec
{
    pub title: Option<String>,
    pub workstations: Vec<Identifier>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MachineRecipeSpec
{
    pub inputs: Vec<MachineSlotSpec>,
    pub outputs: Vec<MachineSlotSpec>,
    pub notes: Vec<String>,
}

/// meta -1 takes any damage
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct MachineSlotSpec
{
    #[serde(default)]
    pub item: Option<Identifier>,
    #[serde(default)]
    pub tag: Option<Identifier>,
    #[serde(default)]
    pub meta: i32,
    #[serde(default = "one")]
    pub count: i32,
    #[serde(default = "always")]
    pub chance: f32,
}

fn anyDamage() -> i32 { -1 }

fn consumed() -> bool { true }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct LootPoolSpec
{
    #[serde(default = "one")]
    pub rolls: i32,
    #[serde(default)]
    pub max_rolls: Option<i32>,
    pub entries: Vec<WeightedLootSpec>,
}

/// no item drops nothing
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct WeightedLootSpec
{
    #[serde(default)]
    pub item: Option<Identifier>,
    #[serde(default)]
    pub meta: i32,
    #[serde(default = "one")]
    pub count: i32,
    #[serde(default)]
    pub max: Option<i32>,
    #[serde(default = "one")]
    pub weight: i32,
    #[serde(default)]
    pub player: bool,
    #[serde(default)]
    pub block_meta: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MachineJobSpec
{
    pub inputs: Vec<JobInputSpec>,
    pub outputs: Vec<JobOutputSpec>,
    pub fluid_inputs: Vec<JobFluidSpec>,
    pub fluid_outputs: Vec<JobFluidSpec>,
    pub duration: i32,
    pub duration_from_fuel: bool,
    pub energy_in: Option<JobEnergySpec>,
    pub energy_out: Option<JobEnergySpec>,
    pub notes: Vec<String>,
}

/// meta -1 takes any damage
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct JobInputSpec
{
    #[serde(default)]
    pub item: Option<Identifier>,
    #[serde(default)]
    pub tag: Option<Identifier>,
    #[serde(default = "anyDamage")]
    pub meta: i32,
    #[serde(default = "one")]
    pub count: i32,
    #[serde(default = "consumed")]
    pub consumed: bool,
    #[serde(default)]
    pub wear: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct JobOutputSpec
{
    #[serde(default)]
    pub item: Option<Identifier>,
    #[serde(default)]
    pub meta: i32,
    #[serde(default = "one")]
    pub count: i32,
    #[serde(default = "always")]
    pub chance: f32,
    #[serde(default)]
    pub from_input: Option<u32>,
    #[serde(default)]
    pub damage: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct JobFluidSpec
{
    #[serde(default)]
    pub fluid: Option<Identifier>,
    #[serde(default)]
    pub tag: Option<Identifier>,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct JobEnergySpec
{
    pub kind: Identifier,
    pub amount: i64,
    #[serde(default)]
    pub per_tick: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct MachineFuelSpec
{
    #[serde(default)]
    pub item: Option<Identifier>,
    #[serde(default)]
    pub tag: Option<Identifier>,
    #[serde(default = "anyDamage")]
    pub meta: i32,
    pub value: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct AccessorySlotSpec
{
    pub tag: Identifier,
    #[serde(default)]
    pub icon: Option<String>,
}

fn ores() -> FeatureStep { FeatureStep::UndergroundOres }

fn baseStone() -> Identifier { Identifier::minecraft("base_stone_overworld") }

fn dirt() -> Identifier { Identifier::minecraft("dirt") }

fn treeHeight() -> i32 { 4 }

fn treeSpread() -> i32 { 3 }

/// earlier steps run first
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "snake_case")]
pub enum FeatureStep
{
    RawGeneration,
    Lakes,
    LocalModifications,
    UndergroundStructures,
    SurfaceStructures,
    Strongholds,
    UndergroundOres,
    UndergroundDecoration,
    FluidSprings,
    VegetalDecoration,
    TopLayerModification,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct FeatureSpec
{
    #[serde(rename = "type")]
    pub kind: FeatureKind,
    #[serde(default = "ores")]
    pub step: FeatureStep,
    #[serde(default = "overworld")]
    pub dimension: Identifier,
    #[serde(default)]
    pub biomes: Option<Identifier>,
    #[serde(default)]
    pub placed: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum FeatureKind
{
    Ore(OreFeatureSpec),
    Tree(TreeFeatureSpec),
    Custom,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct OreFeatureSpec
{
    pub block: Identifier,
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
    #[serde(default = "defaultVein")]
    pub vein_size: i32,
    #[serde(default = "one")]
    pub per_chunk: i32,
    pub height: HeightSpec,
    #[serde(default = "baseStone")]
    pub replaces: Identifier,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum HeightSpec
{
    Uniform
    {
        min: i32, max: i32
    },
    Sum
    {
        draws: Vec<i32>,
        #[serde(default)]
        offset: i32,
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct TreeFeatureSpec
{
    pub log: Identifier,
    #[serde(default)]
    pub log_properties: BTreeMap<String, String>,
    pub leaves: Identifier,
    #[serde(default)]
    pub leaves_properties: BTreeMap<String, String>,
    #[serde(default = "treeHeight")]
    pub min_height: i32,
    #[serde(default = "treeSpread")]
    pub spread: i32,
    #[serde(default = "dirt")]
    pub soil: Identifier,
    #[serde(default = "one")]
    pub per_chunk: i32,
    #[serde(default = "one")]
    pub chance: i32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct FeatureModifySpec
{
    pub disable: Vec<Identifier>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ConditionalPoolSpec
{
    #[serde(default = "one")]
    pub rolls: i32,
    #[serde(default)]
    pub max_rolls: Option<i32>,
    pub entries: Vec<ConditionalLootSpec>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ConditionalLootSpec
{
    #[serde(default)]
    pub item: Option<Identifier>,
    #[serde(default)]
    pub meta: i32,
    #[serde(default = "one")]
    pub count: i32,
    #[serde(default)]
    pub max: Option<i32>,
    #[serde(default = "one")]
    pub weight: i32,
    #[serde(default)]
    pub player: bool,
    #[serde(default)]
    pub block_meta: Option<i32>,
    #[serde(default)]
    pub when: Vec<Identifier>,
    #[serde(default)]
    pub unless: Vec<Identifier>,
    #[serde(default)]
    pub count_by: Option<Identifier>,
}

impl From<LootPoolSpec> for ConditionalPoolSpec
{
    fn from(pool: LootPoolSpec) -> Self
    {
        let entries: Vec<ConditionalLootSpec> = pool
            .entries
            .into_iter()
            .map(|entry| ConditionalLootSpec {
                item: entry.item,
                meta: entry.meta,
                count: entry.count,
                max: entry.max,
                weight: entry.weight,
                player: entry.player,
                block_meta: entry.block_meta,
                when: Vec::new(),
                unless: Vec::new(),
                count_by: None,
            })
            .collect();
        Self { rolls: pool.rolls, max_rolls: pool.max_rolls, entries }
    }
}

impl ConditionalPoolSpec
{
    pub fn plain(&self) -> Option<LootPoolSpec>
    {
        let entries: Option<Vec<WeightedLootSpec>> = self
            .entries
            .iter()
            .map(|entry| {
                let ruled: bool = !entry.when.is_empty() || !entry.unless.is_empty() || entry.count_by.is_some();
                (!ruled).then(|| WeightedLootSpec {
                    item: entry.item.clone(),
                    meta: entry.meta,
                    count: entry.count,
                    max: entry.max,
                    weight: entry.weight,
                    player: entry.player,
                    block_meta: entry.block_meta,
                })
            })
            .collect();
        Some(LootPoolSpec { rolls: self.rolls, max_rolls: self.max_rolls, entries: entries? })
    }
}

fn bucketful() -> i32 { 1000 }

/// full_meta -1 takes any damage
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct FluidContainerSpec
{
    pub full: Identifier,
    #[serde(default)]
    pub full_meta: i32,
    #[serde(default)]
    pub empty: Option<Identifier>,
    pub fluid: Identifier,
    #[serde(default = "bucketful")]
    pub amount: i32,
}

/// meta -1 takes any damage
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ItemFilter
{
    Any,
    Item
    {
        item: Identifier,
        meta: i32,
    },
    Tag(Identifier),
    Except(Identifier),
    Holding(Option<Identifier>),
    Empty,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct JobInputRule
{
    pub input: u32,
    #[serde(default)]
    pub except: Option<Identifier>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct StateCuboid
{
    pub cuboid: Cuboid,
    pub when: BTreeMap<String, String>,
}

/// cuboid metas go unused
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct StateModelSpec
{
    pub cuboids: Vec<StateCuboid>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ItemModifySpec
{
    pub target: Identifier,
    #[serde(default)]
    pub max_stack: Option<i32>,
    #[serde(default)]
    pub max_damage: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct RecipeModifySpec
{
    pub remove: Vec<Identifier>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct MachineModifySpec
{
    pub machine: Identifier,
    #[serde(default)]
    pub remove_outputs: Vec<Identifier>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct LoadConditions
{
    pub loaded: Vec<String>,
    pub missing: Vec<String>,
    pub registered: BTreeMap<String, Vec<Identifier>>,
    pub tag_empty: BTreeMap<String, Vec<Identifier>>,
    pub tag_filled: BTreeMap<String, Vec<Identifier>>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct TemplateBlock
{
    pub block: Identifier,
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
}

/// layers run bottom up
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct StructureTemplateSpec
{
    pub layers: Vec<Vec<String>>,
    pub palette: BTreeMap<String, TemplateBlock>,
    pub chests: BTreeMap<String, Identifier>,
}
