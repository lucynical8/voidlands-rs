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
}
