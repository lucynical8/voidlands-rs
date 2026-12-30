use crate::block::Block;

pub struct Chunk {
    blocks: [Block; 4096],
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            blocks: [Block::Air; 4096],
        }
    }

    pub fn index(x: usize, y: usize, z: usize) -> usize {
        assert!(x < 16 && y < 16 && z < 16);
        x + z * 16 + y * 256
    }

    pub fn get_block(&self, x: usize, y: usize, z: usize) -> Block {
        self.blocks[Self::index(x, y, z)]
    }

    pub fn set_block(&mut self, x: usize, y: usize, z: usize, block: Block) {
        self.blocks[Self::index(x, y, z)] = block;
    }
}
