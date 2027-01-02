use bevy::prelude::*;

use std::collections::HashMap;

use crate::block::Block;
use crate::chunk::Chunk;

#[derive(Resource, Default)]
pub struct VoxelWorld {
    chunks: HashMap<IVec3, Chunk>,
}

impl VoxelWorld {
    pub fn insert_chunk(&mut self, position: IVec3, chunk: Chunk) {
        self.chunks.insert(position, chunk);
    }

    pub fn get_chunk(&self, position: IVec3) -> Option<&Chunk> {
        self.chunks.get(&position)
    }

    pub fn get_chunk_mut(&mut self, position: IVec3) -> Option<&mut Chunk> {
        self.chunks.get_mut(&position)
    }

    pub fn remove_chunk(&mut self, position: IVec3) -> Option<Chunk> {
        self.chunks.remove(&position)
    }

    pub fn get_block(&self, position: IVec3) -> Option<Block> {
        let chunk_position = world_to_chunk(position);
        let local = world_to_local(position);

        let chunk = self.get_chunk(chunk_position)?;

        Some(chunk.get_block(local.x as usize, local.y as usize, local.z as usize))
    }
}

pub fn position_to_block(position: Vec3) -> IVec3 {
    (position + Vec3::splat(0.5)).floor().as_ivec3()
}

pub fn world_to_chunk(position: IVec3) -> IVec3 {
    position.div_euclid(IVec3::splat(16))
}

pub fn world_to_local(position: IVec3) -> IVec3 {
    position.rem_euclid(IVec3::splat(16))
}

pub fn chunk_to_world(position: IVec3) -> IVec3 {
    position * 16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_coordinates() {
        let position = IVec3::new(35, 18, 7);

        assert_eq!(world_to_chunk(position), IVec3::new(2, 1, 0));
        assert_eq!(world_to_local(position), IVec3::new(3, 2, 7));
    }

    #[test]
    fn negative_coordinates() {
        let position = IVec3::new(-1, -16, -17);

        assert_eq!(world_to_chunk(position), IVec3::new(-1, -1, -2));
        assert_eq!(world_to_local(position), IVec3::new(15, 0, 15));
    }

    #[test]
    fn coordinate_roundtrip() {
        let position = IVec3::new(123, -456, 789);

        let chunk = world_to_chunk(position);
        let local = world_to_local(position);

        assert_eq!(chunk_to_world(chunk) + local, position);
    }

    #[test]
    fn world_block_access() {
        let mut world = VoxelWorld::default();

        let mut chunk = Chunk::new();
        chunk.set_block(15, 5, 3, Block::Stone);

        world.insert_chunk(IVec3::new(-1, 0, 0), chunk);

        assert_eq!(world.get_block(IVec3::new(-1, 5, 3)), Some(Block::Stone));

        assert_eq!(world.get_block(IVec3::new(-2, 5, 3)), Some(Block::Air));

        assert_eq!(world.get_block(IVec3::ZERO), None);
    }

    #[test]
    fn position_to_block_boundaries() {
        assert_eq!(
            position_to_block(Vec3::new(-0.6, 0.0, 0.0)),
            IVec3::new(-1, 0, 0)
        );

        assert_eq!(position_to_block(Vec3::new(-0.4, 0.0, 0.0)), IVec3::ZERO);

        assert_eq!(
            position_to_block(Vec3::new(15.5, 0.0, 0.0)),
            IVec3::new(16, 0, 0)
        );
    }
}
