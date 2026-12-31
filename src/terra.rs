use crate::block::Block;
use crate::chunk::Chunk;

use crate::world::chunk_to_world;

use bevy::prelude::*;

use noise::{NoiseFn, Perlin};

pub struct TerrainGenerator {
    noise: Perlin,
}

impl TerrainGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            noise: Perlin::new(seed),
        }
    }

    pub fn generate_chunk(&self, position: IVec3) -> Chunk {
        let mut chunk = Chunk::new();
        let origin = chunk_to_world(position);

        for y in 0..16 {
            for z in 0..16 {
                for x in 0..16 {
                    let local = IVec3::new(x as i32, y as i32, z as i32);
                    let world = origin + local;

                    let block = self.generate_block(world);

                    chunk.set_block(x, y, z, block);
                }
            }
        }
        chunk
    }

    fn generate_block(&self, position: IVec3) -> Block {
        let frequency = 0.065;
        let threshold = 0.0;

        let density = self.noise.get([
            position.x as f64 * frequency,
            position.y as f64 * frequency,
            position.z as f64 * frequency,
        ]);

        if density > threshold {
            Block::Stone
        } else {
            Block::Air
        }
    }
}
