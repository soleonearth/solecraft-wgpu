use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [u8; 4],
    pub ambient_occlusion: f32,
}

#[derive(Default)]
pub struct MeshData {
    pub vertices: Box<[Vertex]>,
    pub indices: Box<[u32]>,
}

#[derive(Default)]
pub struct SectionMeshData {
    pub opaque: MeshData,
    pub water: MeshData,
}
