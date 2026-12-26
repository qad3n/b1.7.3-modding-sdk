use crate::Identifier;
use crate::abi::{BlockPos, Handle, ScreenSpec};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ScreenRequest
{
    RegisterKeybind
    {
        name: String,
        key: i32,
        handler: Handle,
    },

    RegisterScreen
    {
        name: String,
        #[serde(with = "crate::wire::named")]
        spec: ScreenSpec,
        handler: Handle,
    },

    RegisterHud
    {
        handler: Handle,
    },

    /// keyed by vanilla screen class name
    RegisterOverlay
    {
        target: String,
        handler: Handle,
    },

    RegisterPlayerLayer
    {
        handler: Handle,
    },

    TextWidth
    {
        text: String,
    },

    OpenScreen
    {
        player: i32,
        screen: Identifier,
        pos: Option<BlockPos>,
        data: Vec<u8>,
    },

    CloseScreen
    {
        player: i32,
    },

    ScreenSize,

    RegisterTooltip
    {
        handler: Handle,
    },

    SetDynamicTexture
    {
        name: Identifier,
        width: u32,
        height: u32,
        pixels: Vec<u32>,
    },

    RegisterWorldRender
    {
        handler: Handle,
    },

    TerrainSlot
    {
        texture: String,
    },

    TerrainTiles
    {
        texture: String,
        columns: i32,
        rows: i32,
    },

    ItemSlot
    {
        texture: String,
    },

    ScreenCraftSlot
    {
        screen: String,
        first: i32,
        x: i32,
        y: i32,
    },

    PaintSprite
    {
        texture: Identifier,
        size: u32,
        pixels: Vec<u32>,
    },

    SpritePixels
    {
        texture: Identifier,
    },

    Clipboard,
}
