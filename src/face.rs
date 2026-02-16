#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Yellow,
    Green,
    Blue,
    Red,
    Orange,
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let color_code = match self {
            Color::White => "\x1b[37m",
            Color::Yellow => "\x1b[33m",
            Color::Green => "\x1b[32m",
            Color::Blue => "\x1b[34m",
            Color::Red => "\x1b[31m",
            Color::Orange => "\x1b[35m",
        };

        let reset = "\x1b[0m";
        let c_char = match self {
            Color::White => 'W',
            Color::Yellow => 'Y',
            Color::Green => 'G',
            Color::Blue => 'B',
            Color::Red => 'R',
            Color::Orange => 'O',
        };
        if *self == Color::Orange {
            write!(f, "\x1b[38;5;208m{}\x1b[0m", c_char)
        } else {
            write!(f, "{}{}{}", color_code, c_char, reset)
        }
    }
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
