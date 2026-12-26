use crate::ItemStack;
use mod_protocol::abi::{DrawList, DrawOp, GuestReply, OverlayOp, ScreenOp};
use std::cell::RefCell;

mod gui
{
    pub const FACE: u32 = 0xFFC6C6C6;
    pub const LIGHT: u32 = 0xFFFFFFFF;
    pub const SHADOW: u32 = 0xFF555555;
    pub const EDGE: u32 = 0xFF000000;
    pub const SLOT: u32 = 0xFF8B8B8B;
    pub const SLOT_SHADOW: u32 = 0xFF373737;
}

#[derive(Default)]
pub struct Draw
{
    pub(crate) m_list: DrawList,
}

impl Draw
{
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Rect { x, y, w, h, color });
        self
    }

    pub fn gradient(&mut self, x: i32, y: i32, w: i32, h: i32, top: u32, bottom: u32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Gradient { x, y, w, h, top, bottom });
        self
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, color: u32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Text { x, y, text: text.to_owned(), color, shadow: false, centered: false });
        self
    }

    pub fn shadowed(&mut self, x: i32, y: i32, text: &str, color: u32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Text { x, y, text: text.to_owned(), color, shadow: true, centered: false });
        self
    }

    pub fn centered(&mut self, x: i32, y: i32, text: &str, color: u32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Text { x, y, text: text.to_owned(), color, shadow: true, centered: true });
        self
    }

    pub fn texture(&mut self, texture: &str, x: i32, y: i32, u: i32, v: i32, w: i32, h: i32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Texture { texture: texture.to_owned(), x, y, u, v, w, h });
        self
    }

    pub fn region(&mut self, texture: &str, rect: [i32; 4], uv: [f32; 4], size: [f32; 2]) -> &mut Self
    {
        let [x, y, w, h] = rect;
        self.m_list.ops.push(DrawOp::Region { texture: texture.to_owned(), x, y, w, h, uv, size });
        self
    }

    pub fn image(&mut self, texture: &str, x: i32, y: i32, w: i32, h: i32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Image { texture: texture.to_owned(), x, y, w, h });
        self
    }

    pub fn tinted(&mut self, texture: &str, x: i32, y: i32, w: i32, h: i32, color: u32) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::TintedImage { texture: texture.to_owned(), x, y, w, h, color });
        self
    }

    pub fn item(&mut self, x: i32, y: i32, stack: &ItemStack) -> &mut Self
    {
        if let Ok(stack) = stack.toRaw()
        {
            self.m_list.ops.push(DrawOp::Item { x, y, stack });
        }

        self
    }

    pub fn button(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, label: &str) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Button { id, x, y, w, h, label: label.to_owned(), enabled: true });
        self
    }

    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) -> &mut Self
    {
        let rects: [([i32; 4], u32); 19] = [
            ([2, 2, w - 4, h - 4], gui::FACE),
            ([2, 1, w - 5, 1], gui::LIGHT),
            ([1, 2, w - 4, 1], gui::LIGHT),
            ([1, 3, 2, h - 6], gui::LIGHT),
            ([3, 3, 1, 1], gui::LIGHT),
            ([w - 3, 3, 2, h - 5], gui::SHADOW),
            ([3, h - 3, w - 4, 1], gui::SHADOW),
            ([3, h - 2, w - 5, 1], gui::SHADOW),
            ([w - 4, h - 4, 1, 1], gui::SHADOW),
            ([2, 0, w - 5, 1], gui::EDGE),
            ([0, 2, 1, h - 5], gui::EDGE),
            ([3, h - 1, w - 5, 1], gui::EDGE),
            ([w - 1, 3, 1, h - 5], gui::EDGE),
            ([1, 1, 1, 1], gui::EDGE),
            ([w - 3, 1, 1, 1], gui::EDGE),
            ([w - 2, 2, 1, 1], gui::EDGE),
            ([1, h - 3, 1, 1], gui::EDGE),
            ([2, h - 2, 1, 1], gui::EDGE),
            ([w - 2, h - 2, 1, 1], gui::EDGE),
        ];

        for ([left, top, width, height], color) in rects
        {
            self.rect(x + left, y + top, width, height, color);
        }

        self
    }

    pub fn slot(&mut self, x: i32, y: i32, size: i32) -> &mut Self
    {
        self.rect(x, y, size, size, gui::SLOT);
        self.rect(x - 1, y - 1, size + 1, 1, gui::SLOT_SHADOW);
        self.rect(x - 1, y, 1, size, gui::SLOT_SHADOW);
        self.rect(x + size, y - 1, 1, 1, gui::SLOT);
        self.rect(x - 1, y + size, 1, 1, gui::SLOT);
        self.rect(x + size, y, 1, size, gui::LIGHT);
        self.rect(x, y + size, size + 1, 1, gui::LIGHT);
        self
    }

    pub fn particle(&mut self, name: &str, pos: [f64; 3], motion: [f64; 3]) -> &mut Self
    {
        self.m_list.ops.push(DrawOp::Particle { name: name.to_owned(), pos, motion });
        self
    }
}

pub trait Screen
{
    fn init(&mut self, _width: i32, _height: i32, _pos: Option<mod_protocol::abi::BlockPos>, _data: &[u8]) {}
    fn draw(&mut self, draw: &mut Draw, mouse: [i32; 2], partial: f32);
    fn button(&mut self, _id: i32) {}
    fn mouse(&mut self, _x: i32, _y: i32, _button: i32) {}
    fn release(&mut self, _x: i32, _y: i32, _button: i32) {}
    fn key(&mut self, _character: char, _key: i32) {}
    /// needs api 2.7 and never keeps escape
    fn keyCaptured(&mut self, character: char, key: i32) -> bool
    {
        self.key(character, key);
        false
    }
    fn tick(&mut self) {}
    fn close(&mut self) {}
}

pub trait Overlay
{
    fn draw(&mut self, draw: &mut Draw, size: [i32; 2], mouse: [i32; 2]);
    /// true takes the click from the vanilla screen
    fn mouse(&mut self, _x: i32, _y: i32, _button: i32) -> bool { false }
    /// true takes the key from the vanilla screen
    fn key(&mut self, _character: char, _key: i32, _hovered: Option<ItemStack>) -> bool { false }
    /// delta is positive rolled away from the player
    fn scroll(&mut self, _x: i32, _y: i32, _delta: i32) -> bool { false }
    /// hides the slot highlight under the point
    fn covered(&mut self, _x: i32, _y: i32) -> bool { false }
    /// hides other overlays
    fn exclusive(&mut self) -> bool { false }
}

thread_local! {
    static DEFERRED: RefCell<Vec<(u32, ScreenOp)>> = const { RefCell::new(Vec::new()) };
}

// ops sent during a callback wait for it
pub(crate) fn enter(handler: u32, screen: &RefCell<dyn Screen>, op: ScreenOp) -> Option<GuestReply>
{
    let Ok(mut busy) = screen.try_borrow_mut()
    else
    {
        // late draws are dropped
        if !matches!(op, ScreenOp::Draw { .. })
        {
            DEFERRED.with(|deferred| deferred.borrow_mut().push((handler, op)));
        }
        return None;
    };

    let reply: Option<GuestReply> = run(&mut *busy, op);

    while let Some(next) = deferred(handler)
    {
        run(&mut *busy, next);
    }

    reply
}

fn deferred(handler: u32) -> Option<ScreenOp>
{
    DEFERRED.with(|deferred| {
        let mut deferred: std::cell::RefMut<Vec<(u32, ScreenOp)>> = deferred.borrow_mut();
        let index: usize = deferred.iter().position(|(owner, _)| *owner == handler)?;
        Some(deferred.remove(index).1)
    })
}

// a busy overlay takes and draws nothing
pub(crate) fn enterOverlay(overlay: &RefCell<dyn Overlay>, op: OverlayOp) -> GuestReply
{
    match overlay.try_borrow_mut()
    {
        Ok(mut overlay) => runOverlay(&mut *overlay, op),
        Err(_) => GuestReply::Bool(false),
    }
}

fn runOverlay(overlay: &mut dyn Overlay, op: OverlayOp) -> GuestReply
{
    match op
    {
        OverlayOp::Draw { size, mouse } =>
        {
            let mut draw: Draw = Draw::default();
            overlay.draw(&mut draw, size, mouse);
            GuestReply::Draw(draw.m_list)
        }

        OverlayOp::Mouse { x, y, button } => GuestReply::Bool(overlay.mouse(x, y, button)),

        OverlayOp::Key { character, key, hovered } =>
        {
            let character: char = char::from_u32(character).unwrap_or('\0');
            GuestReply::Bool(overlay.key(character, key, hovered.map(ItemStack::fromRaw)))
        }

        OverlayOp::Scroll { x, y, delta } => GuestReply::Bool(overlay.scroll(x, y, delta)),

        OverlayOp::Cover { x, y } => GuestReply::Bool(overlay.covered(x, y)),
        OverlayOp::Exclusive => GuestReply::Bool(overlay.exclusive()),
    }
}

fn run(screen: &mut dyn Screen, op: ScreenOp) -> Option<GuestReply>
{
    match op
    {
        ScreenOp::Init { width, height, pos, data } => screen.init(width, height, pos, &data),

        ScreenOp::Draw { mouse, partial } =>
        {
            let mut draw: Draw = Draw::default();
            screen.draw(&mut draw, mouse, partial);
            return Some(GuestReply::Draw(draw.m_list));
        }

        ScreenOp::Button { id } => screen.button(id),
        ScreenOp::Mouse { x, y, button } => screen.mouse(x, y, button),
        ScreenOp::Key { character, key } =>
        {
            if screen.keyCaptured(char::from_u32(character).unwrap_or('\0'), key)
            {
                return Some(GuestReply::Captured);
            }
        }
        ScreenOp::Tick => screen.tick(),
        ScreenOp::Close => screen.close(),
        ScreenOp::Release { x, y, button } => screen.release(x, y, button),
    }

    None
}
