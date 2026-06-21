use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("event loop: {0}")]
    EventLoop(String),
    #[error("window: {0}")]
    Window(#[from] winit::error::OsError),
    #[error("wgpu surface: {0}")]
    Surface(String),
    #[error("wgpu: {0}")]
    Wgpu(#[from] wgpu::Error),
    #[error("pollster: {0}")]
    Pollster(String),
    #[error("image: {0}")]
    Image(#[from] image::ImageError),
}
