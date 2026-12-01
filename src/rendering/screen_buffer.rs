use std::io::Write;
use termion::cursor::Goto;
use crate::rendering::character::{Character, ContinouslyShaded, TextColor};
use crate::rendering::colors::WHITE;

pub struct ScreenBuffer {
    pub width: u16,
    pub height: u16,
    pub pixel_width: u16,
    pub pixel_height: u16,
    pixel_buffer: Vec<Character<u8, ContinouslyShaded>>,
    text_buffer: Vec<Character<char, TextColor>>,
}

const BRAILE_WIDTH: u16 = 2;
const BRAILE_HEIGHT: u16 = 4;

impl ScreenBuffer {
    pub fn new(width: u16, height: u16) -> ScreenBuffer {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            pixel_width: width * BRAILE_WIDTH,
            pixel_height: height * BRAILE_HEIGHT,
            pixel_buffer: vec![Character::new(0_u8, ContinouslyShaded::new(1.0)); size],
            text_buffer: vec![Character::new(' ', WHITE); size],
        }
    }

    fn index_of(&self, x: u16, y: u16) -> Option<usize> {
        let i = y * self.width + x;
        if i < self.width * self.height {
            Some(i as usize)
        } else {
            None
        }
    }

    pub fn set_pixel(&mut self, x: u16, y: u16, shade: f32) {
        let (charx, chary) = (x / BRAILE_WIDTH, y / BRAILE_HEIGHT);
        let (innerx, innery) = (x % BRAILE_WIDTH, y % BRAILE_HEIGHT);
        let i = self.index_of(charx, chary).unwrap();

        self.pixel_buffer[i] = self.pixel_buffer[i].with_filled(innerx as u8, innery as u8);
        self.pixel_buffer[i].color.update(shade);
    }

    pub fn set_character(&mut self, x: u16, y: u16, s: Character<char, TextColor>) {
        self.index_of(x, y).map(|i| self.text_buffer[i] = s);
    }
    
    pub fn fill_string(&mut self, s: &str, x: u16, y: u16) {
        for (i, c) in s.chars().enumerate() {
            let character: Character<char, TextColor> = Character::new(c, WHITE);
            self.set_character(x + i as u16, y, character);
        }
    }

    pub fn clear(&mut self) {
        self.pixel_buffer.fill(Character::new(0_u8, ContinouslyShaded::new(1.0)));
        self.text_buffer.fill(Character::new(' ', WHITE));
    }

    pub fn write<W: Write>(&self, w: &mut W) {
        let mut output = String::with_capacity(((self.width + 1) * self.height + 8) as usize);
        output.push_str("\x1B[1;1H");
        for y in 0..self.height {
            for x in 0..self.width {
                let p = self.pixel_buffer[self.index_of(x, y).unwrap()];
                let c = self.text_buffer[self.index_of(x, y).unwrap()];
                let s = if c.repr == ' ' { p.to_string() } else { c.to_string() };

                output.push_str(&format!("{}{}", Goto(x + 1, y + 1), s));
            }
        }

        w.write_all(output.as_bytes()).unwrap();
        w.flush().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use crate::rendering::{character::Character, colors::WHITE, screen_buffer::ScreenBuffer};

    #[test]
    fn test_writing_character() {
        let mut buffer = ScreenBuffer::new(10, 10);

        buffer.set_character(2, 2, Character::new('h', WHITE));

        let mut output = Vec::new();
        buffer.write(&mut output);
        let s = String::from_utf8(output).unwrap();

        assert!(s.contains('h'));
    }

    #[test]
    fn test_writing_string() {
        let mut buffer = ScreenBuffer::new(10, 10);

        buffer.fill_string("hello!", 0, 0);

        let mut output = Vec::new();
        buffer.write(&mut output);
        let s = String::from_utf8(output).unwrap();

        assert!(s.contains("h"));
    }
}
