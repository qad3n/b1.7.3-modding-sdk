use crate::behavior::{self, TileBehavior};
use crate::refs::IntoName;
use crate::{Error, Result, dispatch};
use mod_protocol::Identifier;
use mod_protocol::abi::{GameRuleValue, ModifierOperation};
use mod_protocol::spec::{
    AchievementSpec, AttributeSpec, Behavior, DamageTypeSpec, EffectModifierSpec, EffectSpec, EnergyBufferSpec,
    EnergySpec, EntityModelSpec, FaceTextures, FluidSpec, FluidStyle, GameRuleCategory, GameRuleSpec, ParticleSpec,
    PropertySpec, StatFormat, StatSpec, StateVariantSpec, TankSpec, TileEntitySpec, TileMethod,
};
use std::collections::BTreeMap;
use std::rc::Rc;

pub trait Build<S>
{
    fn build(self) -> Result<S>;
}

impl<S> Build<S> for S
{
    fn build(self) -> Result<S> { Ok(self) }
}

// keeps the first bad name for register
fn note<T>(problem: &mut Option<Error>, value: Result<T>) -> Option<T>
{
    match value
    {
        Ok(value) => Some(value),
        Err(error) =>
        {
            problem.get_or_insert(error);
            None
        }
    }
}

fn finish<S>(problem: Option<Error>, spec: S) -> Result<S>
{
    match problem
    {
        Some(error) => Err(error),
        None => Ok(spec),
    }
}

macro_rules! build {
    ($builder:ident => $spec:ident) => {
        impl Build<$spec> for $builder
        {
            fn build(self) -> Result<$spec> { finish(self.m_problem, self.m_spec) }
        }
    };
}

pub struct Effect
{
    m_spec: EffectSpec,
    m_problem: Option<Error>,
}

impl Effect
{
    pub fn new(color: u32) -> Self { Effect { m_spec: EffectSpec { color, ..EffectSpec::default() }, m_problem: None } }

    pub fn beneficial(mut self) -> Self
    {
        self.m_spec.beneficial = true;
        self
    }

    /// `name#index` picks a status icon
    pub fn icon(mut self, texture: &str) -> Self
    {
        self.m_spec.icon = Some(texture.to_owned());
        self
    }

    pub fn modifier(mut self, attribute: impl IntoName, amount: f64, operation: ModifierOperation) -> Self
    {
        if let Some(attribute) = note(&mut self.m_problem, attribute.intoName())
        {
            self.m_spec.modifiers.push(EffectModifierSpec { attribute, amount, operation });
        }

        self
    }

    /// heals when positive and hurts when negative
    pub fn every(mut self, interval: i32, amount: i32) -> Self
    {
        self.m_spec.interval = interval;
        self.m_spec.amount = amount;
        self
    }
}

build!(Effect => EffectSpec);

pub struct Fluid
{
    m_spec: FluidSpec,
    m_problem: Option<Error>,
}

impl Fluid
{
    pub fn new(style: FluidStyle, flowing: impl IntoName, still: impl IntoName) -> Self
    {
        let mut problem: Option<Error> = None;
        let air: Identifier = Identifier::minecraft("air");
        let flowing: Identifier = note(&mut problem, flowing.intoName()).unwrap_or_else(|| air.clone());
        let still: Identifier = note(&mut problem, still.intoName()).unwrap_or(air);
        let spec: FluidSpec = FluidSpec {
            style,
            flowing,
            still,
            bucket: None,
            tick_rate: None,
            decay: None,
            nether_decay: None,
            infinite: None,
        };
        Fluid { m_spec: spec, m_problem: problem }
    }

    pub fn bucket(mut self, item: impl IntoName) -> Self
    {
        self.m_spec.bucket = note(&mut self.m_problem, item.intoName());
        self
    }

    setters! {
        tickRate(i32) => tick_rate;
        decay(i32) => decay;
        netherDecay(i32) => nether_decay;
        infinite(bool) => infinite;
    }
}

build!(Fluid => FluidSpec);

pub struct Particle
{
    m_spec: ParticleSpec,
    m_problem: Option<Error>,
}

impl Particle
{
    pub fn new(base: &str) -> Self
    {
        let spec: ParticleSpec =
            ParticleSpec { base: base.to_owned(), color: None, scale: None, lifetime: None, gravity: None };
        Particle { m_spec: spec, m_problem: None }
    }

    setters! {
        color(u32) => color;
        scale(f32) => scale;
        lifetime(i32) => lifetime;
        gravity(f32) => gravity;
    }
}

build!(Particle => ParticleSpec);

pub struct Achievement
{
    m_spec: AchievementSpec,
    m_problem: Option<Error>,
}

impl Achievement
{
    pub fn new(title: &str, description: &str, icon: impl IntoName) -> Self
    {
        let mut problem: Option<Error> = None;
        let icon: Identifier = note(&mut problem, icon.intoName()).unwrap_or_else(|| Identifier::minecraft("air"));
        let spec: AchievementSpec =
            AchievementSpec { title: title.to_owned(), description: description.to_owned(), icon, parent: None };
        Achievement { m_spec: spec, m_problem: problem }
    }

    pub fn after(mut self, parent: impl IntoName) -> Self
    {
        self.m_spec.parent = note(&mut self.m_problem, parent.intoName());
        self
    }
}

build!(Achievement => AchievementSpec);

pub struct Stat
{
    m_spec: StatSpec,
    m_problem: Option<Error>,
}

impl Stat
{
    pub fn new(title: &str) -> Self
    {
        Stat { m_spec: StatSpec { title: title.to_owned(), format: StatFormat::Number }, m_problem: None }
    }

    pub fn time(mut self) -> Self
    {
        self.m_spec.format = StatFormat::Time;
        self
    }

    pub fn distance(mut self) -> Self
    {
        self.m_spec.format = StatFormat::Distance;
        self
    }
}

build!(Stat => StatSpec);

pub struct Attribute
{
    m_spec: AttributeSpec,
    m_problem: Option<Error>,
}

impl Attribute
{
    pub fn new(default: f64) -> Self
    {
        Attribute { m_spec: AttributeSpec { default, min: f64::MIN, max: f64::MAX }, m_problem: None }
    }

    pub fn range(mut self, min: f64, max: f64) -> Self
    {
        self.m_spec.min = min;
        self.m_spec.max = max;
        self
    }
}

build!(Attribute => AttributeSpec);

pub struct GameRule
{
    m_spec: GameRuleSpec,
    m_problem: Option<Error>,
}

impl GameRule
{
    pub fn flag(default: bool) -> Self { Self::with(GameRuleValue::Bool(default)) }

    pub fn number(default: i32) -> Self { Self::with(GameRuleValue::Int(default)) }

    fn with(default: GameRuleValue) -> Self
    {
        let spec: GameRuleSpec =
            GameRuleSpec { default, category: GameRuleCategory::default(), min: i32::MIN, max: i32::MAX };
        GameRule { m_spec: spec, m_problem: None }
    }

    pub fn category(mut self, category: GameRuleCategory) -> Self
    {
        self.m_spec.category = category;
        self
    }

    pub fn range(mut self, min: i32, max: i32) -> Self
    {
        self.m_spec.min = min;
        self.m_spec.max = max;
        self
    }
}

build!(GameRule => GameRuleSpec);

pub struct Energy
{
    m_spec: EnergySpec,
    m_problem: Option<Error>,
}

impl Energy
{
    pub fn new(label: &str, worth: i64) -> Self
    {
        Energy { m_spec: EnergySpec { worth, label: label.to_owned() }, m_problem: None }
    }
}

build!(Energy => EnergySpec);

pub struct DamageType
{
    m_spec: DamageTypeSpec,
    m_problem: Option<Error>,
}

impl DamageType
{
    pub fn new() -> Self { DamageType { m_spec: DamageTypeSpec::default(), m_problem: None } }

    pub fn message(mut self, key: &str) -> Self
    {
        self.m_spec.message = key.to_owned();
        self
    }
}

impl Default for DamageType
{
    fn default() -> Self { Self::new() }
}

build!(DamageType => DamageTypeSpec);

pub struct Property
{
    pub(crate) m_spec: PropertySpec,
}

impl Property
{
    pub fn bool(name: &str) -> Self { Self::values(name, &["false", "true"]) }

    pub fn values(name: &str, values: &[&str]) -> Self
    {
        Property {
            m_spec: PropertySpec {
                name: name.to_owned(),
                values: values.iter().map(|value| (*value).to_owned()).collect(),
            },
        }
    }

    pub fn range(name: &str, low: i32, high: i32) -> Self
    {
        let values: Vec<String> = (low..=high).map(|value| value.to_string()).collect();
        Property { m_spec: PropertySpec { name: name.to_owned(), values } }
    }
}

pub struct Variant
{
    pub(crate) m_spec: StateVariantSpec,
}

impl Variant
{
    pub fn when(pairs: &[(&str, &str)]) -> Self
    {
        let when: BTreeMap<String, String> =
            pairs.iter().map(|(property, value)| ((*property).to_owned(), (*value).to_owned())).collect();
        Variant { m_spec: StateVariantSpec { when, texture: None, textures: None } }
    }

    pub fn texture(mut self, texture: &str) -> Self
    {
        self.m_spec.texture = Some(texture.to_owned());
        self
    }

    pub fn faces(mut self, faces: FaceTextures) -> Self
    {
        self.m_spec.textures = Some(faces);
        self
    }
}

/// capacity in thousandths of a bucket
pub struct Tank
{
    pub(crate) m_spec: TankSpec,
}

impl Tank
{
    pub fn new(capacity: i32) -> Self { Tank { m_spec: TankSpec { capacity, ..TankSpec::default() } } }

    pub fn accepts(mut self, fluids: &[&str]) -> Self
    {
        self.m_spec.accepts = fluids.iter().map(|fluid| (*fluid).to_owned()).collect();
        self
    }

    /// one bit per face
    pub fn inputFaces(mut self, faces: u8) -> Self
    {
        self.m_spec.input_faces = faces;
        self
    }

    /// one bit per face
    pub fn outputFaces(mut self, faces: u8) -> Self
    {
        self.m_spec.output_faces = faces;
        self
    }
}

pub struct EnergyBuffer
{
    pub(crate) m_spec: EnergyBufferSpec,
}

impl EnergyBuffer
{
    pub fn new(kind: &str, capacity: i64) -> Self
    {
        EnergyBuffer { m_spec: EnergyBufferSpec { kind: kind.to_owned(), capacity, ..EnergyBufferSpec::default() } }
    }

    pub fn input(mut self, rate: i64) -> Self
    {
        self.m_spec.input = rate;
        self
    }

    pub fn output(mut self, rate: i64) -> Self
    {
        self.m_spec.output = rate;
        self
    }

    /// one bit per face
    pub fn inputFaces(mut self, faces: u8) -> Self
    {
        self.m_spec.input_faces = faces;
        self
    }

    /// one bit per face
    pub fn outputFaces(mut self, faces: u8) -> Self
    {
        self.m_spec.output_faces = faces;
        self
    }
}

pub struct Tile
{
    pub(crate) m_spec: TileEntitySpec,
    pub(crate) m_behavior: Option<Rc<dyn TileBehavior>>,
    pub(crate) m_model: Option<EntityModelSpec>,
    pub(crate) m_screenSynced: bool,
}

impl Tile
{
    pub fn new(behavior: impl TileBehavior + 'static) -> Self
    {
        Tile {
            m_spec: TileEntitySpec::default(),
            m_behavior: Some(Rc::new(behavior)),
            m_model: None,
            m_screenSynced: false,
        }
    }

    pub fn plain() -> Self
    {
        Tile { m_spec: TileEntitySpec::default(), m_behavior: None, m_model: None, m_screenSynced: false }
    }

    pub fn inventory(mut self, slots: i32) -> Self
    {
        self.m_spec.inventory = slots;
        self
    }

    pub fn ticks(mut self) -> Self
    {
        self.m_spec.ticks = true;
        self
    }

    pub fn synced(mut self) -> Self
    {
        self.m_spec.sync = true;
        self
    }

    /// needs api 2.4 and only reaches open screens
    pub fn screenSynced(mut self) -> Self
    {
        self.m_spec.sync = true;
        self.m_screenSynced = true;
        self
    }

    pub fn model(mut self, model: EntityModelSpec) -> Self
    {
        self.m_model = Some(model);
        self
    }

    pub fn tank(mut self, tank: Tank) -> Self
    {
        self.m_spec.tank = Some(tank.m_spec);
        self
    }

    pub fn energy(mut self, buffer: EnergyBuffer) -> Self
    {
        self.m_spec.energy = Some(buffer.m_spec);
        self
    }

    pub(crate) fn spec(&self) -> TileEntitySpec
    {
        let behavior: Option<Behavior<TileMethod>> = self.m_behavior.as_ref().map(|behavior| {
            let methods: Vec<TileMethod> = behavior::methods(behavior.overridden(), &behavior::TILE_METHODS);
            Behavior { handle: dispatch::addTile(Rc::clone(behavior)), methods }
        });
        TileEntitySpec { behavior, ..self.m_spec.clone() }
    }
}
