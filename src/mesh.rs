use crate::block::Block;
use crate::chunk::Chunk;

use bevy::prelude::*;

use bevy::{asset::RenderAssetUsages, mesh::Indices, render::render_resource::PrimitiveTopology};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Face {
    Front, Back,
    Left, Right,
    Top, Bottom,
}

impl Face {
    pub fn normal(self) -> Vec3 {
        match self {
            Face::Front => Vec3::Z,
            Face::Back => Vec3::NEG_Z,
            Face::Left => Vec3::NEG_X,
            Face::Right => Vec3::X,
            Face::Top => Vec3::Y,
            Face::Bottom => Vec3::NEG_Y,
        }
    }

    #[rustfmt::skip]
    pub fn vertices(self) -> [[f32; 3]; 4] {
        match self {
            Face::Front => [
                [-0.5, -0.5,  0.5],
                [ 0.5, -0.5,  0.5],
                [ 0.5,  0.5,  0.5],
                [-0.5,  0.5,  0.5],
            ],
            Face::Back => [
                [ 0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5,  0.5, -0.5],
                [ 0.5,  0.5, -0.5],
            ],
            Face::Left => [
                [-0.5, -0.5, -0.5],
                [-0.5, -0.5,  0.5],
                [-0.5,  0.5,  0.5],
                [-0.5,  0.5, -0.5],
            ],
            Face::Right => [
                [ 0.5, -0.5,  0.5],
                [ 0.5, -0.5, -0.5],
                [ 0.5,  0.5, -0.5],
                [ 0.5,  0.5,  0.5],
            ],
            Face::Top => [
                [-0.5,  0.5,  0.5],
                [ 0.5,  0.5,  0.5],
                [ 0.5,  0.5, -0.5],
                [-0.5,  0.5, -0.5],
            ],
            Face::Bottom => [
                [-0.5, -0.5, -0.5],
                [ 0.5, -0.5, -0.5],
                [ 0.5, -0.5,  0.5],
                [-0.5, -0.5,  0.5],
            ],
        }
    }
}

#[derive(Default)]
pub struct MeshData {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl MeshData {
    pub fn add_face(&mut self, position: Vec3, face: Face) {
        let index = self.positions.len() as u32;

        for vertex in face.vertices() {
            let vertex = Vec3::from_array(vertex) + position;

            self.positions.push(vertex.to_array());
            self.normals.push(face.normal().to_array());
        }

        #[rustfmt::skip]
        self.uvs.extend([
            [0.0, 1.0],
            [1.0, 1.0],
            [1.0, 0.0],
            [0.0, 0.0],
        ]);

        #[rustfmt::skip]
        self.indices.extend([
            index,
            index + 1,
            index + 2,
            index,
            index + 2,
            index + 3,
        ]);
    }

    pub fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

pub fn create_chunk_mesh(chunk: &Chunk) -> Mesh {
    let mut data = MeshData::default();

    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let block = chunk.get_block(x, y, z);
                if block == Block::Air {
                    continue;
                }

                let position = Vec3::new(x as f32, y as f32, z as f32);

                if z == 15 || chunk.get_block(x, y, z + 1).is_trans() {
                    data.add_face(position, Face::Front);
                }
                if z == 0 || chunk.get_block(x, y, z - 1).is_trans() {
                    data.add_face(position, Face::Back);
                }
                if x == 0 || chunk.get_block(x - 1, y, z).is_trans() {
                    data.add_face(position, Face::Left);
                }
                if x == 15 || chunk.get_block(x + 1, y, z).is_trans() {
                    data.add_face(position, Face::Right);
                }
                if y == 15 || chunk.get_block(x, y + 1, z).is_trans() {
                    data.add_face(position, Face::Top);
                }
                if y == 0 || chunk.get_block(x, y - 1, z).is_trans() {
                    data.add_face(position, Face::Bottom);
                }
            }
        }
    }
    data.build()
}
