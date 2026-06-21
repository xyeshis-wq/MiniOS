use wgpu::Queue;

use crate::camera::Camera2D;
use crate::input::InputState;
use crate::render::SpriteRenderer;
use crate::texture::GpuTexture;

/// Доступно при `Game::init`: устройство, очередь, формат свапа, рендерер и белая текстура для примитивов.
pub struct InitContext<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub surface_format: wgpu::TextureFormat,
    pub sprites: &'a mut SpriteRenderer,
    /// 1×1 белая текстура для `draw_colored_rect`.
    pub white_texture: &'a GpuTexture,
}

/// Один кадр: время, ввод, камера, размер окна, спрайты.
pub struct FrameContext<'a> {
    pub dt: f32,
    pub time: f32,
    pub input: &'a InputState,
    pub width: f32,
    pub height: f32,
    pub camera: Camera2D,
    pub sprites: &'a mut SpriteRenderer,
    pub white_texture: &'a GpuTexture,
    queue: &'a Queue,
}

impl<'a> FrameContext<'a> {
    pub(crate) fn new(
        dt: f32,
        time: f32,
        input: &'a InputState,
        width: f32,
        height: f32,
        camera: Camera2D,
        sprites: &'a mut SpriteRenderer,
        white_texture: &'a GpuTexture,
        queue: &'a Queue,
    ) -> Self {
        Self {
            dt,
            time,
            input,
            width,
            height,
            camera,
            sprites,
            white_texture,
            queue,
        }
    }

    /// Обновить матрицу камеры на GPU (вызывайте после изменения `camera` или размера окна).
    pub fn apply_camera(&self) {
        let vp = self
            .camera
            .view_proj(self.width, self.height);
        self.sprites.set_view_proj(self.queue, vp);
    }
}

impl InitContext<'_> {
    pub fn load_texture(&self, path: impl AsRef<std::path::Path>) -> Result<GpuTexture, crate::error::EngineError> {
        GpuTexture::from_path(
            self.device,
            self.queue,
            self.sprites.texture_bind_group_layout(),
            path,
        )
    }
}
