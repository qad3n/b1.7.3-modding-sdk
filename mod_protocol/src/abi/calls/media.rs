use crate::abi::BlockPos;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum MediaRequest
{
    Import
    {
        text: String, limit: MediaLimit
    },

    /// forgets finished jobs once asked
    Status
    {
        job: i32
    },

    /// start is the world time playback began
    Play
    {
        world: i32, pos: BlockPos, song: Song
    },

    InsertHeld
    {
        world: i32, pos: BlockPos, player: i32
    },

    Cancel
    {
        job: i32
    },
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct MediaLimit
{
    pub seconds: i32,
    pub bytes: i64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Song
{
    pub hash: String,
    pub title: String,
    pub start: i64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum MediaStatus
{
    Running,
    Done(MediaInfo),
    Failed(String),
    Unknown,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct MediaInfo
{
    pub hash: String,
    pub title: String,
    pub seconds: i32,
    pub bytes: i64,
}
