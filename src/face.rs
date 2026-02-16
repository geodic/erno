#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Yellow,
    Green,
    Blue,
    Red,
    Orange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Face {
    pub stickers: Vec<Color>,
}

impl Face {
    pub fn new(color: Color, size: usize) -> Self {
        Self {
            stickers: vec![color; size * size],
        }
    }
}
