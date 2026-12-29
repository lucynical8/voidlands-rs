#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Block {
    #[default]
    Air, Dirt,
    Grass,
    Stone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockTexture {
    Dirt,
    GrassTop,
    GrassSide,
    Stone,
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
}
