use super::World;
use crate::rt::call;
use crate::{Result, expectFloat, expectUnit};
use mod_protocol::abi::{BlockPos, RegistryRequest, WorldRequest};

impl World
{
    pub fn explosionResistance(block: i32) -> f32
    {
        expectFloat(call(RegistryRequest::ExplosionResistance { block })).unwrap_or(0.0)
    }

    pub fn blastBlock(self, pos: BlockPos, chance: f32) -> Result<()>
    {
        expectUnit(call(WorldRequest::BlastBlock { world: self.dimension, pos, chance }))
    }

    pub fn blockDensity(self, from: [f64; 3], entity: i32) -> f32
    {
        expectFloat(call(WorldRequest::BlockDensity { world: self.dimension, from, id: entity })).unwrap_or(0.0)
    }

    /// vanilla uses 0.3 drop and 1 damage
    pub fn explodeWith(self, at: [f64; 3], power: f32, drop: f32, damage: f32, fire: bool) -> Result<()>
    {
        expectUnit(call(WorldRequest::ExplodeWith { world: self.dimension, at, power, drop, damage, fire }))
    }
}
