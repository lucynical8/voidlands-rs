use crate::mesh::Face;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Block {
    Air, Dirt, Grass, Stone,
}

impl Block {
    pub fn is_solid(self) -> bool {
        match self {
            Block::Air => false,
            Block::Dirt => true,
            Block::Grass => true,
            Block::Stone => true,
        }
    }

    pub fn is_trans(self) -> bool {
        match self {
            Block::Air => true,
            Block::Dirt => false,
            Block::Grass => false,
            Block::Stone => false,
        }
    }

    pub fn texture(self, face: Face) -> BlockTexture {
        match self {
            Block::Air => unreachable!(),
            Block::Dirt => BlockTexture::Dirt,
            Block::Stone => BlockTexture::Stone,
            Block::Grass => match face {
                Face::Top => BlockTexture::GrassTop,
                Face::Bottom => BlockTexture::Dirt,
                _ => BlockTexture::GrassSide,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockTexture {
    Dirt,
    GrassTop,
    GrassSide,
    Stone,
}

impl BlockTexture {
    pub fn index(self) -> usize {
        match self {
            BlockTexture::Dirt => 0,
            BlockTexture::GrassTop => 1,
            BlockTexture::GrassSide => 2,
            BlockTexture::Stone => 3,
        }
    }

    pub fn uvs(self) -> [[f32; 2]; 4] {
        let atlas_size: usize = 1;

        let index = self.index();

        let size = 1.0 / atlas_size as f32;

        let u = (index % atlas_size) as f32 * size;
        let v = (index / atlas_size) as f32 * size;

        [[u, v + size], [u + size, v + size], [u + size, v], [u, v]]
    }
}
