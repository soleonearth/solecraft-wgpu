use wgpu::{
    Buffer, BufferUsages, Device, IndexFormat, RenderPass, VertexBufferLayout, VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
    vertex_attr_array,
};

use crate::{
    chunk::MAX_SECTIONS_PER_COLUMN,
    mesh::{MeshData, SectionMeshData, Vertex},
};

pub(super) type ColumnMeshes = [SectionMeshes; MAX_SECTIONS_PER_COLUMN];

pub(super) const VERTEX_LAYOUT: VertexBufferLayout<'static> = VertexBufferLayout {
    array_stride: size_of::<Vertex>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Float32],
};

pub(super) struct SectionMeshes {
    pub opaque: Option<Mesh>,
    pub water: Option<Mesh>,
}

impl SectionMeshes {
    pub fn upload(device: &Device, data: SectionMeshData) -> Self {
        Self {
            opaque: Mesh::upload(device, data.opaque),
            water: Mesh::upload(device, data.water),
        }
    }
}

pub(super) struct Mesh {
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    index_count: u32,
}

impl Mesh {
    fn upload(device: &Device, data: MeshData) -> Option<Self> {
        if data.indices.is_empty() {
            return None;
        }

        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Chunk Vertex Buffer"),
            contents: bytemuck::cast_slice(&data.vertices),
            usage: BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Chunk Index Buffer"),
            contents: bytemuck::cast_slice(&data.indices),
            usage: BufferUsages::INDEX,
        });

        Some(Self {
            vertex_buffer,
            index_buffer,
            index_count: data.indices.len() as u32,
        })
    }

    pub fn draw(&self, pass: &mut RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.index_count, 0, 0..1);
    }
}
