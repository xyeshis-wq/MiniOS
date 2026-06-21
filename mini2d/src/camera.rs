use glam::{Mat4, Vec2};

/// Ортографическая 2D-камера: видимая область в мировых единицах, Y вверх.
#[derive(Clone, Debug)]
pub struct Camera2D {
    /// Центр камеры в мире.
    pub position: Vec2,
    /// Половина ширины/высоты видимой области (в мировых единицах).
    pub half_extents: Vec2,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            half_extents: Vec2::new(320.0, 240.0),
        }
    }
}

impl Camera2D {
    pub fn new(position: Vec2, half_extents: Vec2) -> Self {
        Self {
            position,
            half_extents,
        }
    }

    /// Матрица вида-проекции: мир → NDC, Y вверх (как в математике), Z в диапазоне wgpu.
    pub fn view_proj(&self, surface_width: f32, surface_height: f32) -> Mat4 {
        let aspect = surface_width / surface_height.max(1.0);
        let mut he = self.half_extents;
        he.x = he.y * aspect;

        let left = self.position.x - he.x;
        let right = self.position.x + he.x;
        let bottom = self.position.y - he.y;
        let top = self.position.y + he.y;

        // Ortho Y-up, depth 0..1 для wgpu.
        let proj = Mat4::orthographic_rh(left, right, bottom, top, 0.0, 1.0);
        proj
    }
}
