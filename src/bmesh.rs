use crate::block::Block;
use crate::chunk::Chunk;

use crate::world::{VoxelWorld, chunk_to_world};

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
    #[rustfmt::skip]
    pub const ALL: [Self; 6] = [
        Self::Front, Self::Back,
        Self::Left, Self::Right,
        Self::Top, Self::Bottom,
    ];

    pub fn normal(self) -> Vec3 {
        self.offset().as_vec3()
    }

    #[rustfmt::skip]
    pub fn offset(self) -> IVec3 {
        match self {
            Face::Front => IVec3::Z, Face::Back => IVec3::NEG_Z,
            Face::Left => IVec3::NEG_X, Face::Right => IVec3::X,
            Face::Top => IVec3::Y, Face::Bottom => IVec3::NEG_Y,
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
    pub fn add_face(&mut self, position: Vec3, face: Face, block: Block) {
        let index = self.positions.len() as u32;

        for vertex in face.vertices() {
            let vertex = Vec3::from_array(vertex) + position;

            self.positions.push(vertex.to_array());
            self.normals.push(face.normal().to_array());
        }

        self.uvs.extend(block.texture(face).uvs());

        #[rustfmt::skip]
        self.indices.extend([
            index, index + 1, index + 2,
            index, index + 2, index + 3,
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

pub fn create_chunk_mesh(world: &VoxelWorld, position: IVec3) -> Mesh {
    let chunk = world.get_chunk(position).unwrap();
    let origin = chunk_to_world(position);

    let mut data = MeshData::default();

    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let block = chunk.get_block(x, y, z);
                if block == Block::Air {
                    continue;
                }

                let local = IVec3::new(x as i32, y as i32, z as i32);

                for face in Face::ALL {
                    let neighbour = get_neighbour(world, chunk, origin, local + face.offset());

                    if neighbour.is_trans() {
                        data.add_face(local.as_vec3(), face, block);
                    }
                }
            }
        }
    }
    data.build()
}

fn get_neighbour(world: &VoxelWorld, chunk: &Chunk, origin: IVec3, local: IVec3) -> Block {
    if (0..16).contains(&local.x) && (0..16).contains(&local.y) && (0..16).contains(&local.z) {
        chunk.get_block(local.x as usize, local.y as usize, local.z as usize)
    } else {
        world.get_block(origin + local).unwrap_or(Block::Air)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_chunk_face_culling() {
        let mut world = VoxelWorld::default();

        let mut chunk_a = Chunk::new();
        chunk_a.set_block(15, 5, 5, Block::Stone);

        world.insert_chunk(IVec3::ZERO, chunk_a);

        let mesh = create_chunk_mesh(&world, IVec3::ZERO);

        assert_eq!(mesh.count_vertices(), 24);

        let mut chunk_b = Chunk::new();
        chunk_b.set_block(0, 5, 5, Block::Stone);

        world.insert_chunk(IVec3::X, chunk_b);

        let mesh_a = create_chunk_mesh(&world, IVec3::ZERO);
        let mesh_b = create_chunk_mesh(&world, IVec3::X);

        assert_eq!(mesh_a.count_vertices(), 20);
        assert_eq!(mesh_b.count_vertices(), 20);
    }
}
