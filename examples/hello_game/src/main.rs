//! Пример игры на Mini2D: квадрат, управляемый стрелками, и спрайт (если положить `assets/ball.png`).

use glam::{Vec2, Vec4};
use mini2d::{EngineError, FrameContext, Game, GpuTexture, InitContext};
use winit::keyboard::KeyCode;

struct HelloGame {
    ball: Option<GpuTexture>,
    player_pos: Vec2,
}

impl Game for HelloGame {
    fn title() -> &'static str {
        "Mini2D — hello_game"
    }

    fn init(ctx: &mut InitContext) -> Result<Self, EngineError> {
        let ball = GpuTexture::from_path(
            ctx.device,
            ctx.queue,
            ctx.sprites.texture_bind_group_layout(),
            "assets/ball.png",
        )
        .ok();

        Ok(Self {
            ball,
            player_pos: Vec2::ZERO,
        })
    }

    fn update(&mut self, ctx: &mut FrameContext) {
        let speed = 220.0 * ctx.dt;
        if ctx.input.key_held(KeyCode::ArrowLeft) {
            self.player_pos.x -= speed;
        }
        if ctx.input.key_held(KeyCode::ArrowRight) {
            self.player_pos.x += speed;
        }
        if ctx.input.key_held(KeyCode::ArrowUp) {
            self.player_pos.y += speed;
        }
        if ctx.input.key_held(KeyCode::ArrowDown) {
            self.player_pos.y -= speed;
        }

        ctx.camera.position = self.player_pos;
    }

    fn draw(&mut self, ctx: &mut FrameContext) {
        // Фоновые «плитки» — цветные прямоугольники на GPU.
        for i in -4..=4 {
            for j in -4..=4 {
                let c = ((i + j) & 1) as f32;
                let col = Vec4::new(0.15 + c * 0.08, 0.18, 0.22 + (1.0 - c) * 0.06, 1.0);
                ctx.sprites.draw_colored_rect(
                    ctx.white_texture,
                    self.player_pos + Vec2::new(i as f32 * 64.0, j as f32 * 64.0),
                    Vec2::splat(30.0),
                    col,
                );
            }
        }

        if let Some(ref tex) = self.ball {
            ctx.sprites.draw_textured_rect(
                tex,
                self.player_pos,
                Vec2::splat(48.0),
                Vec2::ZERO,
                Vec2::ONE,
                Vec4::ONE,
            );
        } else {
            ctx.sprites.draw_colored_rect(
                ctx.white_texture,
                self.player_pos,
                Vec2::splat(40.0),
                Vec4::new(0.2, 0.85, 0.45, 1.0),
            );
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    mini2d::run::<HelloGame>()?;
    Ok(())
}
