use anyhow::Result;
use glam::{Mat4, Vec3};
use std::borrow::Cow;
use std::time::Instant;
use wgpu::util::DeviceExt;
use winit::{
    event::*,
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 3],
    uv: [f32; 2],
}

impl Vertex {
    fn desc<'a>() -> wgpu::VertexBufferLayout<'a> {
        use std::mem;
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 12,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}

// Un cubo con UVs para todas las caras
const VERTICES: &[Vertex] = &[
    // Frente (z+)
    Vertex { pos: [-1.0, -1.0,  1.0], uv: [0.0, 1.0] },
    Vertex { pos: [ 1.0, -1.0,  1.0], uv: [1.0, 1.0] },
    Vertex { pos: [ 1.0,  1.0,  1.0], uv: [1.0, 0.0] },
    Vertex { pos: [-1.0,  1.0,  1.0], uv: [0.0, 0.0] },
    // Atrás (z-)
    Vertex { pos: [ 1.0, -1.0, -1.0], uv: [0.0, 1.0] },
    Vertex { pos: [-1.0, -1.0, -1.0], uv: [1.0, 1.0] },
    Vertex { pos: [-1.0,  1.0, -1.0], uv: [1.0, 0.0] },
    Vertex { pos: [ 1.0,  1.0, -1.0], uv: [0.0, 0.0] },
    // Izquierda (x-)
    Vertex { pos: [-1.0, -1.0, -1.0], uv: [0.0, 1.0] },
    Vertex { pos: [-1.0, -1.0,  1.0], uv: [1.0, 1.0] },
    Vertex { pos: [-1.0,  1.0,  1.0], uv: [1.0, 0.0] },
    Vertex { pos: [-1.0,  1.0, -1.0], uv: [0.0, 0.0] },
    // Derecha (x+)
    Vertex { pos: [ 1.0, -1.0,  1.0], uv: [0.0, 1.0] },
    Vertex { pos: [ 1.0, -1.0, -1.0], uv: [1.0, 1.0] },
    Vertex { pos: [ 1.0,  1.0, -1.0], uv: [1.0, 0.0] },
    Vertex { pos: [ 1.0,  1.0,  1.0], uv: [0.0, 0.0] },
    // Abajo (y-)
    Vertex { pos: [-1.0, -1.0, -1.0], uv: [0.0, 1.0] },
    Vertex { pos: [ 1.0, -1.0, -1.0], uv: [1.0, 1.0] },
    Vertex { pos: [ 1.0, -1.0,  1.0], uv: [1.0, 0.0] },
    Vertex { pos: [-1.0, -1.0,  1.0], uv: [0.0, 0.0] },
    // Arriba (y+)
    Vertex { pos: [-1.0,  1.0,  1.0], uv: [0.0, 1.0] },
    Vertex { pos: [ 1.0,  1.0,  1.0], uv: [1.0, 1.0] },
    Vertex { pos: [ 1.0,  1.0, -1.0], uv: [1.0, 0.0] },
    Vertex { pos: [-1.0,  1.0, -1.0], uv: [0.0, 0.0] },
];

const INDICES: &[u16] = &[
    0, 1, 2, 0, 2, 3,       // Frente
    4, 5, 6, 4, 6, 7,       // Atrás
    8, 9,10, 8,10,11,       // Izquierda
    12,13,14,12,14,15,      // Derecha
    16,17,18,16,18,19,      // Abajo
    20,21,22,20,22,23,      // Arriba
];

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    mvp: [[f32; 4]; 4],
}

impl Uniforms {
    fn new() -> Self {
        Self { mvp: Mat4::IDENTITY.to_cols_array_2d() }
    }
}

// (Rest of the GfxState, create_checker_texture, main loop igual al código largo anterior)

fn main() -> Result<()> {
    // contenido igual al que ya te di
    Ok(())
}
