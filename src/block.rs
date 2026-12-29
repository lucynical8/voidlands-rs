#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    #[default]
    Air,
    Dirt,
    Grass,
    Stone,
}
