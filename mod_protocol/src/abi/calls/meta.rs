use crate::Identifier;
use crate::abi::{ConfigOption, EventKind, Handle, Permission, Priority};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum MetaRequest
{
    Subscribe
    {
        kind: EventKind,
        custom: Option<Identifier>,
        priority: Priority,
        receive_canceled: bool,
        handler: Handle,
    },

    DefineEvent
    {
        id: Identifier,
    },

    PostEvent
    {
        id: Identifier,
        data: Vec<u8>,
    },

    RegisterCommand
    {
        name: String,
        permission: Permission,
        usage: String,
        handler: Handle,
    },

    ConfigValue
    {
        key: String,
    },

    Translate
    {
        key: String,
    },

    IsClient,

    IsLoaded
    {
        modid: String,
    },

    DefineConfigOptions
    {
        #[serde(with = "crate::wire::named")]
        options: Vec<ConfigOption>,
    },

    /// sends no ConfigChanged to the caller
    SetConfigValue
    {
        key: String,
        value: String,
    },

    ModName
    {
        modid: String,
    },
}
