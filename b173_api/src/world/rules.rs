use crate::rt::call;
use crate::{IntoName, Result, expectRule, expectUnit};
use mod_protocol::Identifier;
use mod_protocol::abi::{GameRuleValue, WorldRequest};

/// multiplayer clients see defaults
pub fn gameRule(rule: impl IntoName) -> Result<GameRuleValue>
{
    let rule: Identifier = rule.vanillaName()?;
    expectRule(call(WorldRequest::GameRule { rule }))
}

pub fn setGameRule(rule: impl IntoName, value: GameRuleValue) -> Result<()>
{
    let rule: Identifier = rule.vanillaName()?;
    expectUnit(call(WorldRequest::SetGameRule { rule, value }))
}
