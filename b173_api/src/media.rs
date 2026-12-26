use crate::reply::{expectBool, expectInt, expectUnit};
use crate::rt::call;
use crate::{BlockPos, Player, Result, World};
use mod_protocol::abi::{HostReply, MediaLimit, MediaRequest, MediaStatus, Song};

/// needs api 2.1
pub fn importMedia(text: &str, limit: MediaLimit) -> Result<i32>
{
    expectInt(call(MediaRequest::Import { text: text.to_owned(), limit }))
}

/// needs api 2.1 and answers a finish once
pub fn mediaStatus(job: i32) -> MediaStatus
{
    match call(MediaRequest::Status { job })
    {
        HostReply::Media(status) => status,
        HostReply::Error(reason) => MediaStatus::Failed(reason),
        _ => MediaStatus::Unknown,
    }
}

/// needs api 2.8
pub fn cancelMedia(job: i32) -> bool { expectBool(call(MediaRequest::Cancel { job })).unwrap_or(false) }

/// needs api 2.1
pub fn playSong(world: World, pos: BlockPos, song: Song) -> Result<()>
{
    expectUnit(call(MediaRequest::Play { world: world.dimension, pos, song }))
}

/// needs api 2.1
pub fn insertHeld(world: World, pos: BlockPos, player: Player) -> Result<()>
{
    expectUnit(call(MediaRequest::InsertHeld { world: world.dimension, pos, player: player.id }))
}
