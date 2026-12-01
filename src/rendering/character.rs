use std::fmt::{Debug, Display};

#[derive(Debug, Clone, Copy)]
pub struct TextColor([u8; 3]);

impl TextColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self::from([r, g, b])
    }

    pub const fn from(value: [u8; 3]) -> Self {
        Self(value)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContinouslyShaded {
    shade_sum: f32,
    count: f32,
}

impl ContinouslyShaded {
    pub fn new(shade: f32) -> Self {
        Self { shade_sum: shade, count: 1.0 }
    }

    pub fn update(&mut self, shade: f32) {
        self.shade_sum += shade;
        self.count += 1.0;
    }
}

trait Rgb { fn rgb(&self) -> [u8; 3]; }

impl Rgb for TextColor {
    fn rgb(&self) -> [u8; 3] { self.0 }
}

impl Rgb for ContinouslyShaded {
    fn rgb(&self) -> [u8; 3] { [(self.shade_sum / self.count * 255.0).round() as u8; 3] }
}

#[derive(Debug, Clone, Copy)]
pub struct Character<T, C> {
    pub repr: T,
    pub color: C,
}

impl<T, C> Character<T, C> {
    pub fn new(repr: T, color: C) -> Self {
        Self { repr, color }
    }
}

impl<C> Character<u8, C> {
    pub fn with_filled(mut self, x: u8, y: u8) -> Self {
        let into = if y < 3 { x * 3 + y } else { x + 6 };
        let mask = 0x1 << into;
        self.repr |= mask;
        self
    }

    pub fn filled(mut self) -> Self {
        self.repr = 0b1111_1111;
        self
    }
}

impl Character<u8, ContinouslyShaded> {
    fn with_filled_shade(self, x: u8, y: u8, shade: f32) -> Self {
        let mut s = self.with_filled(x, y);
        s.color.update(shade);
        s
    }
}


impl<C> Character<char, C> {
    pub fn with_character(&mut self, character: char) -> &mut Self {
        self.repr = character;
        self
    }
}

trait DisplayAsChar {
    fn character(&self) -> char;
}

impl DisplayAsChar for char { fn character(&self) -> char { *self } }

impl DisplayAsChar for u8 {
    fn character(&self) -> char {
        let blank = '⠀'; // blank braile character

        char::from_u32(blank as u32 + *self as u32).unwrap()
    }
}

impl<T, C> Display for Character<T, C>
where T: DisplayAsChar, C: Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let color = self.color.rgb();
        write!(f, "\x1b[38;2;{};{};{}m{}", color[0], color[1], color[2], self.repr.character())
    }
}

