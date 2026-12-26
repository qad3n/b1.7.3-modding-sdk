use crate::Identifier;
use crate::abi::{BlockPos, Holder, StackRef};
use crate::spec::AttachmentSpec;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum StoredRequest
{
    TileData
    {
        world: i32, pos: BlockPos
    },

    SetTileData
    {
        world: i32, pos: BlockPos, data: Vec<u8>
    },

    EntityData
    {
        world: i32, id: i32
    },

    SetEntityData
    {
        world: i32, id: i32, data: Vec<u8>
    },

    WorldData
    {
        key: String
    },

    SetWorldData
    {
        key: String, data: Vec<u8>
    },

    PlayerData
    {
        player: i32, key: String
    },

    SetPlayerData
    {
        player: i32, key: String, data: Vec<u8>
    },

    SyncedData
    {
        world: i32, id: i32
    },

    SetSyncedData
    {
        world: i32, id: i32, data: Vec<u8>
    },

    StackComponent
    {
        at: StackRef, component: Identifier
    },

    SetStackComponent
    {
        at: StackRef, component: Identifier, data: Vec<u8>
    },

    SharedData
    {
        key: String
    },

    /// empty bytes remove the key
    SetSharedData
    {
        key: String, data: Vec<u8>
    },

    EntityValue
    {
        world: i32, id: i32, key: String, saved: bool
    },

    /// empty data clears the value
    SetEntityValue
    {
        world: i32, id: i32, key: String, saved: bool, kept: bool, data: Vec<u8>
    },

    Declare
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: AttachmentSpec,
    },

    Fetch
    {
        holder: Holder, name: Identifier
    },

    Store
    {
        holder: Holder, name: Identifier, data: Option<Vec<u8>>
    },
}
