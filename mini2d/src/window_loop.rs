use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::event_loop::EventLoop;
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

use glam::Vec2;

use crate::camera::Camera2D;
use crate::error::EngineError;
use crate::frame::{FrameContext, InitContext};
use crate::game::Game;
use crate::input::InputState;
use crate::render::SpriteRenderer;
use crate::texture::GpuTexture;

const MAX_QUADS: u32 = 10_000;

struct GpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    size: PhysicalSize<u32>,
}

pub fn run<G: Game + 'static>() -> Result<(), EngineError> {
    let event_loop = EventLoop::new().map_err(|e| EngineError::EventLoop(format!("{e:?}")))?;
    let mut app = App::<G> {
        window: None,
        gpu: None,
        sprites: None,
        white: None,
        game: None,
        input: InputState::default(),
        last_frame: Instant::now(),
        time_secs: 0.0,
        camera: Camera2D::default(),
        title: G::title(),
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| EngineError::EventLoop(format!("{e:?}")))?;
    Ok(())
}

struct App<G: Game> {
    window: Option<Arc<Window>>,
    gpu: Option<GpuState>,
    sprites: Option<SpriteRenderer>,
    white: Option<GpuTexture>,
    game: Option<G>,
    input: InputState,
    last_frame: Instant,
    time_secs: f32,
    camera: Camera2D,
    title: &'static str,
}

impl<G: Game + 'static> ApplicationHandler for App<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title(self.title)
                        .with_inner_size(winit::dpi::LogicalSize::new(960.0, 540.0)),
                )
                .expect("create window"),
        );
        self.window = Some(window.clone());

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance
            .create_surface(window.clone())
            .expect("create surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("adapter");

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("mini2d_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                memory_hints: Default::default(),
            },
            None,
        ))
        .expect("device");

        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: caps.present_modes[0],
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let mut sprites = SpriteRenderer::new(&device, format, MAX_QUADS);
        let white = GpuTexture::solid_white(&device, &queue, sprites.texture_bind_group_layout());

        let mut init_ctx = InitContext {
            device: &device,
            queue: &queue,
            surface_format: format,
            sprites: &mut sprites,
            white_texture: &white,
        };

        let game = G::init(&mut init_ctx).expect("game init");

        self.gpu = Some(GpuState {
            device,
            queue,
            surface,
            config,
            size,
        });
        self.sprites = Some(sprites);
        self.white = Some(white);
        self.game = Some(game);

        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.size = new_size;
                    gpu.config.width = new_size.width.max(1);
                    gpu.config.height = new_size.height.max(1);
                    gpu.surface.configure(&gpu.device, &gpu.config);
                }
                if let Some(w) = self.window.as_ref() {
                    w.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                self.tick_and_draw();
                if let Some(w) = self.window.as_ref() {
                    w.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            if !self.input.keys_held.contains(&key) {
                                self.input.keys_held.push(key);
                                self.input.keys_pressed.push(key);
                            }
                        }
                        ElementState::Released => {
                            self.input.keys_held.retain(|k| *k != key);
                        }
                    }
                }
                if let Some(w) = self.window.as_ref() {
                    w.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = Vec2::new(position.x as f32, position.y as f32);
                let delta = p - self.input.mouse_pos;
                self.input.mouse_delta += delta;
                self.input.mouse_pos = p;
                if let Some(w) = self.window.as_ref() {
                    w.request_redraw();
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if button == MouseButton::Left {
                    match state {
                        ElementState::Pressed => {
                            self.input.mouse_left_held = true;
                            self.input.mouse_left_pressed = true;
                        }
                        ElementState::Released => {
                            self.input.mouse_left_held = false;
                        }
                    }
                }
                if let Some(w) = self.window.as_ref() {
                    w.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.gpu = None;
        self.sprites = None;
        self.white = None;
        self.game = None;
        self.window = None;
    }
}

impl<G: Game> App<G> {
    fn tick_and_draw(&mut self) {
        let Some(gpu) = &mut self.gpu else { return };
        let Some(sprites) = &mut self.sprites else { return };
        let Some(white) = &self.white else { return };
        let Some(game) = &mut self.game else { return };
        let Some(_window) = &self.window else { return };

        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        self.time_secs += dt;

        sprites.clear_frame();

        let w = gpu.size.width.max(1) as f32;
        let h = gpu.size.height.max(1) as f32;

        let mut frame = FrameContext::new(
            dt,
            self.time_secs,
            &self.input,
            w,
            h,
            self.camera.clone(),
            sprites,
            white,
            &gpu.queue,
        );

        game.update(&mut frame);
        self.camera = frame.camera.clone();

        frame.apply_camera();
        game.draw(&mut frame);

        self.input.clear_frame();

        let output = match gpu.surface.get_current_texture() {
            Ok(o) => o,
            Err(e) => {
                eprintln!("mini2d: get_current_texture: {e:?}");
                return;
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("mini2d_frame"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mini2d_main_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.06,
                            g: 0.07,
                            b: 0.09,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            sprites.upload_and_draw(&gpu.device, &gpu.queue, &mut pass);
        }

        gpu.queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }
}
