use crate::error::EngineError;
use crate::frame::{FrameContext, InitContext};

/// Ваша игра: загрузка ресурсов, логика кадра, отрисовка спрайтов.
pub trait Game: Sized {
    fn title() -> &'static str;

    fn init(ctx: &mut InitContext) -> Result<Self, EngineError>;

    fn update(&mut self, ctx: &mut FrameContext);

    fn draw(&mut self, ctx: &mut FrameContext);
}
