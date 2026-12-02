use std::{fmt::{Debug, Display}, iter::Sum, ops::{Add, Div}, usize};

const fn braile_byte_index(x: u8, y: u8) -> u8 {
    if y < 3 { x * 3 + y } else { x + 6 }
}

#[derive(Debug, Clone, Copy)]
pub struct TextColor([u8; 3]);

impl TextColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self::from([r, g, b])
    }

    pub const fn from(value: [u8; 3]) -> Self {
        Self(value)
    }

    pub const fn from_shade(shade: f32) -> Self {
        Self::from([(shade * 255.0).round() as u8; 3])
    }
}

impl Default for TextColor {
    fn default() -> Self { Self([0; 3]) }
}

#[derive(Debug, Clone, Copy)]
pub struct SubcharacterColor<C> {
    colors: [Option<C>; 8],
}

impl<C> SubcharacterColor<C> {
    pub fn update(&mut self, x: u8, y: u8, shade: C) {
        self.colors[braile_byte_index(x, y) as usize].as_mut().map(|f| *f = shade);
    }
}

impl<C: Default + Copy> Default for SubcharacterColor<C> {
    fn default() -> Self {
        Self { colors: [Some(C::default()); 8] }
    }
}

trait Rgb { fn rgb(&self) -> [u8; 3]; }

impl Rgb for TextColor {
    fn rgb(&self) -> [u8; 3] { self.0 }
}

impl<C: Rgb> Rgb for SubcharacterColor<C> {
    fn rgb(&self) -> [u8; 3] {
        let col_c = self.colors.iter().flatten().count() as f32;
        self.colors.iter()
            .flatten()
            .map(Rgb::rgb)
            .fold([0.0; 3], |acc: [f32; 3], c| [acc[0] + c[0] as f32, acc[1] + c[1] as f32, acc[2] + c[2] as f32])
            .map(|c| (c as f32 / col_c as f32).round() as u8)
    }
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
    pub fn fill(&mut self, x: u8, y: u8) {
        let mask = 0x1 << braile_byte_index(x, y);
        self.repr |= mask;
    }
}

impl<C> Character<u8, SubcharacterColor<C>> {
    pub fn fill_and_color(&mut self, x: u8, y: u8, color: C) {
        self.fill(x, y);
        self.color.update(x, y, color);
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

