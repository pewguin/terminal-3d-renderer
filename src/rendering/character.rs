use std::fmt::{Debug, Display};

use crate::{math::vector::Vector, rendering::colors::WHITE};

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
pub struct Character<T> {
    pub color: TextColor,
    pub repr: T,
}

impl<T> Character<T> {
    pub fn shaded(self, normal: Vector) -> Self {
        let m = (normal.normalized().dot(Vector::new(0.0, 1.0, 0.0)) + 1.0) / 2.0;
        let c = self.color.0.map(|v| (v as f32 * m).round() as u8);

        Self { color: TextColor::from(c), repr: self.repr }
    }

    pub fn colored(&mut self, color: TextColor) -> &mut Self {
        self.color = color;
        self
    }

    pub fn new(repr: T, color: TextColor) -> Self {
        Self { repr, color }
    }
}

impl<D: Default> Default for Character<D> {
    fn default() -> Self {
        Self { color: WHITE.into(), repr: D::default() }
    }
}

impl Character<u8> {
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

impl Character<char> {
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

impl<T> Display for Character<T>
where T: DisplayAsChar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\x1b[38;2;{};{};{}m{}", self.color.0[0], self.color.0[1], self.color.0[2], self.repr.character())
    }
}

