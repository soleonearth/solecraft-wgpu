#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Block {
    Air,
    Dirt,
    Grass,
    Water,
}

impl Block {
    pub fn is_solid(self) -> bool {
        matches!(self, Self::Dirt | Self::Grass)
    }

    pub(super) fn color(self) -> [u8; 4] {
        use Block::*;
        match self {
            Air => [0, 0, 0, 0],
            Dirt => [255, 127, 127, 255],
            Grass => [127, 255, 127, 255],
            Water => [127, 127, 255, 127],
        }
    }
}
