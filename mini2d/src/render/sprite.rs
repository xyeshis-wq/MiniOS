use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec4};
use wgpu::util::DeviceExt;

use crate::texture::GpuTexture;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
}

struct DrawBatch {
    bind_group: Arc<wgpu::BindGroup>,
    first_index: u32,
    index_count: u32,
}

/// Накопление спрайтов за кадр; сбрасывается каждый кадр. Рисование выполняет движок после `Game::draw`.
pub struct SpriteRenderer {
    pipeline: wgpu::RenderPipeline,
    pub(crate) texture_layout: wgpu::BindGroupLayout,
    uniform_layout: wgpu::BindGroupLayout,
    uniform_buffer: wgpu::Buffer,
    uniform_bind: wgpu::BindGroup,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    max_vertices: u32,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    batches: Vec<DrawBatch>,
    /// Указатель на `BindGroup` последнего батча (сравнение только в одном потоке за кадр).
    current_batch_ptr: Option<*const wgpu::BindGroup>,
}

impl SpriteRenderer {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        max_quads: u32,
    ) -> Self {
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mini2d_tex_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mini2d_global_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mini2d_pipeline_layout"),
            bind_group_layouts: &[&uniform_layout, &texture_layout],
            push_constant_ranges: &[],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mini2d_sprite_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../shaders/sprite.wgsl").into()),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mini2d_sprite_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x2,
                        1 => Float32x2,
                        2 => Float32x4,
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mini2d_globals"),
            contents: bytemuck::bytes_of(&Globals {
                view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let uniform_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mini2d_globals_bind"),
            layout: &uniform_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let max_vertices = max_quads.saturating_mul(4).max(4);
        let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mini2d_sprite_vb"),
            contents: &vec![0u8; (max_vertices as usize) * std::mem::size_of::<Vertex>()],
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        let max_indices = max_quads.saturating_mul(6).max(6);
        let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mini2d_sprite_ib"),
            contents: &vec![0u8; (max_indices as usize) * std::mem::size_of::<u32>()],
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            pipeline,
            texture_layout,
            uniform_layout,
            uniform_buffer,
            uniform_bind,
            vertex_buffer: vb,
            index_buffer: ib,
            max_vertices,
            vertices: Vec::new(),
            indices: Vec::new(),
            batches: Vec::new(),
            current_batch_ptr: None,
        }
    }

    pub fn texture_bind_group_layout(&self) -> &wgpu::BindGroupLayout {
        &self.texture_layout
    }

    pub fn uniform_bind_group_layout(&self) -> &wgpu::BindGroupLayout {
        &self.uniform_layout
    }

    pub(crate) fn set_view_proj(&self, queue: &wgpu::Queue, view_proj: Mat4) {
        let g = Globals {
            view_proj: view_proj.to_cols_array_2d(),
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&g));
    }

    pub(crate) fn clear_frame(&mut self) {
        self.vertices.clear();
        self.indices.clear();
        self.batches.clear();
        self.current_batch_ptr = None;
    }

    /// Прямоугольник в мире (центр + половина размера), UV в 0..1, умножение цвета (тинт / альфа).
    pub fn draw_textured_rect(
        &mut self,
        texture: &GpuTexture,
        center: Vec2,
        half_size: Vec2,
        uv_min: Vec2,
        uv_max: Vec2,
        color: Vec4,
    ) {
        let bind_ptr: *const wgpu::BindGroup = std::ptr::from_ref(&texture.bind_group);

        let base_v = self.vertices.len() as u32;
        let c = color.to_array();

        let corners = [
            center + Vec2::new(-half_size.x, -half_size.y),
            center + Vec2::new(half_size.x, -half_size.y),
            center + Vec2::new(half_size.x, half_size.y),
            center + Vec2::new(-half_size.x, half_size.y),
        ];
        let uvs = [
            [uv_min.x, uv_max.y],
            [uv_max.x, uv_max.y],
            [uv_max.x, uv_min.y],
            [uv_min.x, uv_min.y],
        ];

        for i in 0..4 {
            self.vertices.push(Vertex {
                position: corners[i].to_array(),
                uv: uvs[i],
                color: c,
            });
        }

        self.indices.extend_from_slice(&[
            base_v,
            base_v + 1,
            base_v + 2,
            base_v,
            base_v + 2,
            base_v + 3,
        ]);

        match self.current_batch_ptr {
            Some(p) if p == bind_ptr => {
                if let Some(b) = self.batches.last_mut() {
                    b.index_count += 6;
                }
            }
            _ => {
                self.batches.push(DrawBatch {
                    bind_group: texture.bind_group.clone(),
                    first_index: (self.indices.len() - 6) as u32,
                    index_count: 6,
                });
                self.current_batch_ptr = Some(bind_ptr);
            }
        }
    }

    /// Залитый прямоугольник (использует белую 1×1 текстуру из `InitContext`).
    pub fn draw_colored_rect(
        &mut self,
        white: &GpuTexture,
        center: Vec2,
        half_size: Vec2,
        color: Vec4,
    ) {
        self.draw_textured_rect(white, center, half_size, Vec2::ZERO, Vec2::ONE, color);
    }

    pub(crate) fn upload_and_draw<'a>(
        &'a self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'a>,
    ) {
        if self.vertices.is_empty() {
            return;
        }

        if (self.vertices.len() as u32) > self.max_vertices {
            return;
        }

        queue.write_buffer(
            &self.vertex_buffer,
            0,
            bytemuck::cast_slice(&self.vertices),
        );
        queue.write_buffer(
            &self.index_buffer,
            0,
            bytemuck::cast_slice(&self.indices),
        );

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.uniform_bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);

        for b in &self.batches {
            pass.set_bind_group(1, b.bind_group.as_ref(), &[]);
            pass.draw_indexed(b.first_index..b.first_index + b.index_count, 0, 0..1);
        }
    }
}
