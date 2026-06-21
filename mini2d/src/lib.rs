//! Mini2D — небольшой 2D-движок с рендерингом на GPU через [wgpu].
//!
//! Игра реализует трейт [`Game`]: `init`, `update`, `draw`. Движок открывает окно,
//! держит цикл событий и передаёт вам [`FrameContext`] с рендерером и вводом.

mod camera;
mod error;
mod frame;
mod game;
mod input;
mod render;
mod texture;
mod window_loop;

pub use camera::Camera2D;
pub use error::EngineError;
pub use frame::{FrameContext, InitContext};
pub use game::Game;
pub use input::InputState;
pub use render::SpriteRenderer;
pub use texture::GpuTexture;
pub use window_loop::run;
