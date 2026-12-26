use super::{BlockPos, EntityInfo, StackData};
use crate::Identifier;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum DrawOp
{
    Rect
    {
        x: i32, y: i32, w: i32, h: i32, color: u32
    },

    Gradient
    {
        x: i32, y: i32, w: i32, h: i32, top: u32, bottom: u32
    },

    Text
    {
        x: i32, y: i32, text: String, color: u32, shadow: bool, centered: bool
    },

    Texture
    {
        texture: String, x: i32, y: i32, u: i32, v: i32, w: i32, h: i32
    },

    Item
    {
        x: i32, y: i32, stack: StackData
    },

    Image
    {
        texture: String, x: i32, y: i32, w: i32, h: i32
    },

    Button
    {
        id: i32, x: i32, y: i32, w: i32, h: i32, label: String, enabled: bool
    },

    Particle
    {
        name: String, pos: [f64; 3], motion: [f64; 3]
    },

    Region
    {
        texture: String, x: i32, y: i32, w: i32, h: i32, uv: [f32; 4], size: [f32; 2]
    },

    TintedImage
    {
        texture: String, x: i32, y: i32, w: i32, h: i32, color: u32
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct DrawList
{
    pub ops: Vec<DrawOp>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct SlotSpec
{
    pub index: i32,
    pub x: i32,
    pub y: i32,
    pub output: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct ScreenSpec
{
    pub width: i32,
    pub height: i32,
    pub background: Option<String>,
    pub title: String,
    /// slots without a block drop on close
    pub slots: Vec<SlotSpec>,
    pub player_inventory: Option<[i32; 2]>,
    pub transparent: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum BipedPart
{
    Head,
    Body,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
    Cloak,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct PlayerLayer
{
    pub texture: String,
    pub color: u32,
    pub parts: Vec<BipedPart>,
    pub inflate: f32,
    pub glow: bool,
    pub scale: f32,
    pub blend: bool,
    pub ops: Vec<ModelOp>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum OverlayOp
{
    Draw
    {
        size: [i32; 2], mouse: [i32; 2]
    },

    Mouse
    {
        x: i32, y: i32, button: i32
    },

    Key
    {
        character: u32, key: i32, hovered: Option<StackData>
    },

    Scroll
    {
        x: i32, y: i32, delta: i32
    },

    Cover
    {
        x: i32, y: i32
    },
    /// hides every other overlay
    Exclusive,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ScreenOp
{
    Init
    {
        width: i32,
        height: i32,
        pos: Option<BlockPos>,
        data: Vec<u8>,
    },

    Draw
    {
        mouse: [i32; 2],
        partial: f32,
    },

    Button
    {
        id: i32,
    },

    Mouse
    {
        x: i32,
        y: i32,
        button: i32,
    },

    Key
    {
        character: u32,
        key: i32,
    },
    Tick,
    Close,
    Release
    {
        x: i32,
        y: i32,
        button: i32,
    },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct PoseInput
{
    pub entity: EntityInfo,
    pub walk: f32,
    pub walk_speed: f32,
    pub age: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub partial: f32,
    pub on_ground: bool,
    pub riding: bool,
    pub ridden_by_local: bool,
    pub riding_local: bool,
    pub rider_size: f32,
    /// counts down from 10 after a hit
    pub hurt_time: i32,
    pub synced: Vec<u8>,
}

/// GL transforms after the -1 scale flip
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ModelOp
{
    Push,
    Pop,
    Translate([f32; 3]),
    Rotate(f32, [f32; 3]),
    Scale([f32; 3]),
    Color([f32; 4]),
    Texture(String),
    Blend(bool),
    Part
    {
        part: u16,
        rotation: [f32; 3],
        pivot: [f32; 3],
    },
    Rest(u16),
    /// faces the camera like RenderSnowball
    FaceCamera,
    /// four vertices of x y z u v
    Quads(Vec<[f32; 5]>),
    Normal([f32; 3]),
    Lighting(bool),
    HeldItem
    {
        part: u16,
        stack: StackData,
    },
    Item
    {
        stack: StackData,
        brightness: f32,
    },
    /// one unit per font pixel
    Text
    {
        text: String,
        x: i32,
        y: i32,
        color: u32,
    },
    DepthMask(bool),
}

/// model replaces ModelBase.render
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Pose
{
    pub pre: Vec<ModelOp>,
    pub model: Vec<ModelOp>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct FaceOverlay
{
    pub sprite: i32,
    /// 0xFFFFFF keeps the sprite colors
    pub color: u32,
    pub glow: bool,
    pub lift: f32,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct ItemModelSpec
{
    pub cuboids: Vec<crate::spec::Cuboid>,
    pub tile: Option<Identifier>,
    pub pose: Pose,
}
