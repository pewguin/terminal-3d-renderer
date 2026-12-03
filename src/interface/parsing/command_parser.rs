use std::time::Duration;

pub enum TransformationKind {
    Translate,
    Rotate,
}

pub struct TransformationAxes {
    pub x: bool,
    pub y: bool,
    pub z: bool
}

#[derive(Debug, Clone, Copy)]
pub enum InterpolationMode {
    Instant,
    Linear { duration: Duration },
    Continuous,
    Oscillation { period: Duration },
}

pub struct Transformation {
    pub targ: Option<u32>,
    pub kind: TransformationKind,
    pub axes: TransformationAxes,
    pub amount: f32,
    pub interpolation: InterpolationMode,
}

struct Cursor<'a> {
    wr: &'a str,
    i: usize
}

impl<'a> Cursor<'a> {
    fn new(input: &'a str) -> Self {
        Self { wr: input, i: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.wr.as_bytes().get(self.i).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let p = self.peek()?;
        self.i += 1;
        Some(p)
    }

    fn unsigned(&mut self) -> Result<Option<u32>, String> {
        let start = self.i;
        while matches!(self.peek(), Some(b'0'..=b'9')) { self.i += 1; }
        if start == self.i { return Ok(None); }
        self.wr[start..self.i].parse().map(Some).map_err(|_| format!("parse error of uint in {}", self.wr[start..self.i].to_string()))
    }

    fn float(&mut self) -> Result<Option<f32>, String> {
        let start = self.i;
        if self.peek() == Some(b'-') { self.i += 1; }
        while matches!(self.peek(), Some(b'0'..=b'9' | b'.')) { self.i += 1; }
        if start == self.i { return Ok(None); }
        self.wr[start..self.i].parse().map(Some).map_err(|_| format!("parse error of float in {}", self.wr[start..self.i].to_string()))
    }
}


