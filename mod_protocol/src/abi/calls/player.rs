use crate::Identifier;
use crate::abi::StackData;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum PlayerRequest
{
    Players
    {
        world: Option<i32>,
    },

    Chat
    {
        player: Option<i32>,
        message: String,
    },

    Give
    {
        player: i32,
        stack: StackData,
    },

    HeldStack
    {
        player: i32,
    },

    SetHeldStack
    {
        player: i32,
        stack: Option<StackData>,
    },

    Teleport
    {
        player: i32,
        dimension: i32,
        pos: [f64; 3],
    },

    LocalPlayer,

    IsOp
    {
        player: i32,
    },

    DamageHeld
    {
        player: i32,
        amount: i32,
    },

    DigSpeed
    {
        player: i32,
        block: i32,
    },

    SetItemInUse
    {
        player: i32,
        ticks: i32,
    },

    StopUsingItem
    {
        player: i32,
    },

    UnlockAchievement
    {
        player: i32,
        achievement: Identifier,
    },

    HasAchievement
    {
        player: i32,
        achievement: Identifier,
    },

    AddStat
    {
        player: i32,
        stat: String,
        amount: i32,
    },

    StatValue
    {
        player: i32,
        stat: String,
    },

    SwapAccessory
    {
        player: i32,
        slot: Identifier,
    },

    ToolSpeed
    {
        player: i32,
        block: i32,
    },
}
