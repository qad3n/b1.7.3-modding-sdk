use crate::{Config, Result};
use mod_protocol::Identifier;
use serde::Serialize;
use serde::de::DeserializeOwned;

mod blocks;
mod builders;
mod content;
mod custom;
mod entities;
mod items;
mod machines;
mod net;
mod recipes;
mod services;
mod ui;
mod world;

pub use blocks::{BlockSpecBuilder, Blocks};
pub use builders::{
    Achievement, Attribute, Build, DamageType, Effect, Energy, EnergyBuffer, Fluid, GameRule, Particle, Property, Stat,
    Tank, Tile, Variant,
};
pub(crate) use content::registered;
pub use content::{
    Achievements, Attachments, Attributes, Components, ConfigTasks, DamageTypes, Effects, Energies, Fluids, GameRules,
    Loot, LootQuery, Particles, PoolBuilder, Stats, Tags, registryList, tagValues, tagsOf,
};
pub use custom::{DataMap, ModRegistries, ModRegistry};
pub use entities::{Entities, TileEntities};
pub use items::{ItemSpecBuilder, Items};
pub use machines::{MachineRecipeBuilder, Machines};
pub use net::{Channels, Commands, Events, Keybinds};
pub use recipes::{Recipes, ShapedBuilder};
pub use services::Services;
pub use ui::{ScreenBuilder, Screens};
pub use world::{Dimension, Dimensions, SpawnQuery, Structure, Structures, Worldgen, spawnEntry};

pub struct RegisterCtx
{
    pub(crate) m_modId: String,
}

impl RegisterCtx
{
    pub fn modId(&self) -> &str { &self.m_modId }

    pub fn blocks(&mut self) -> Blocks { Blocks }

    pub fn items(&mut self) -> Items { Items }

    pub fn entities(&mut self) -> Entities { Entities }

    pub fn tileEntities(&mut self) -> TileEntities { TileEntities }

    pub fn recipes(&mut self) -> Recipes { Recipes }

    pub fn events(&mut self) -> Events { Events }

    pub fn commands(&mut self) -> Commands { Commands }

    pub fn keybinds(&mut self) -> Keybinds { Keybinds }

    pub fn channels(&mut self) -> Channels { Channels }

    pub fn screens(&mut self) -> Screens { Screens }

    pub fn config(&mut self) -> Config { Config }

    pub fn services(&mut self) -> Services { Services }

    pub fn tags(&mut self) -> Tags { Tags }

    pub fn registries(&mut self) -> ModRegistries { ModRegistries }

    pub fn components(&mut self) -> Components { Components }

    pub fn attachments(&mut self) -> Attachments { Attachments }

    pub fn configTasks(&mut self) -> ConfigTasks { ConfigTasks }

    pub fn loot(&mut self) -> Loot { Loot }

    pub fn fluids(&mut self) -> Fluids { Fluids }

    pub fn effects(&mut self) -> Effects { Effects }

    pub fn particles(&mut self) -> Particles { Particles }

    pub fn achievements(&mut self) -> Achievements { Achievements }

    pub fn stats(&mut self) -> Stats { Stats }

    pub fn attributes(&mut self) -> Attributes { Attributes }

    pub fn gameRules(&mut self) -> GameRules { GameRules }

    pub fn energy(&mut self) -> Energies { Energies }

    pub fn damageTypes(&mut self) -> DamageTypes { DamageTypes }

    pub fn machines(&mut self) -> Machines { Machines }

    pub fn accessories(&mut self) -> crate::Accessories { crate::Accessories }

    pub fn worldgen(&mut self) -> Worldgen { Worldgen }

    pub fn dimensions(&mut self) -> Dimensions { Dimensions }

    pub fn structures(&mut self) -> Structures { Structures }

    pub fn lang(&mut self) -> Lang { Lang }
}

pub struct Lang;

impl Lang
{
    pub fn translate(&self, key: &str) -> String { crate::world::translate(key) }
}

fn named<E: std::fmt::Display>(parsed: std::result::Result<Identifier, E>, what: &str) -> Option<Identifier>
{
    parsed.map_err(|error| crate::warn(&format!("{what}: {error}"))).ok()
}

pub fn ownIdentifier(name: &str) -> Result<Identifier> { Ok(Identifier::parseIn(name, &crate::modId())?) }

#[deprecated(note = "use toBytes")]
pub fn bytes<T: Serialize>(value: &T) -> Vec<u8> { toBytes(value) }

pub fn fromBytes<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> { Ok(mod_protocol::wire::decodeStored(bytes)?) }

pub fn toBytes<T: Serialize>(value: &T) -> Vec<u8> { crate::world::encode(value) }

#[cfg(test)]
mod tests
{
    use super::*;
    use serde::Deserialize;

    const SWELL: f32 = 0.75;
    const TARGET: i32 = 42;

    #[derive(Serialize, Deserialize, PartialEq, Debug, Default)]
    struct Shown
    {
        m_dark: bool,
        m_swell: f32,
        m_target: Option<i32>,
    }

    #[test]
    fn from_bytes_reads_synced_bytes_as_set_synced_stores_them_and_plain_to_bytes()
    {
        let shown: Shown = Shown { m_dark: true, m_swell: SWELL, m_target: Some(TARGET) };

        let stored: Vec<u8> = mod_protocol::wire::encodeStored(&shown);
        let positional: Option<Shown> = crate::world::decode(&stored).ok();
        assert_ne!(positional.as_ref(), Some(&shown), "the positional decode poses used before misreads stored bytes");
        assert_eq!(fromBytes::<Shown>(&stored).ok(), Some(shown), "fromBytes reads the stored form");

        let plain: Shown = Shown { m_dark: false, m_swell: SWELL, m_target: None };
        assert_eq!(fromBytes::<Shown>(&toBytes(&plain)).ok(), Some(plain), "toBytes output still reads back");
    }
}
