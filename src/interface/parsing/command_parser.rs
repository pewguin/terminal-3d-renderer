use std::time::Duration;

use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub enum TransformationKind {
    Translate,
    Rotate,
    Scale,
}

#[derive(Debug, Clone, Copy)]
pub struct TransformationAxes {
    pub x: bool,
    pub y: bool,
    pub z: bool
}

impl TransformationAxes {
    pub fn to_vec3(&self) -> Vec3 {
        let to_f = |b: bool| { if b { 1.0 } else { 0.0 } };
        Vec3::new(to_f(self.x), to_f(self.y), to_f(self.z))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum InterpolationKind {
    Instant,
    Linear { duration: f32 },
    Continuous,
    Oscillation { period: f32 },
}

#[derive(Debug, Clone, Copy)]
pub struct Transformation {
    pub kind: TransformationKind,
    pub axes: TransformationAxes,
    pub amount: f32,
    pub interpolation: InterpolationKind,
    pub time: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum CommandKind {
    Transform(Transformation),
    Select,
    Open,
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

fn parse_transformation(c: &mut Cursor) -> Result<Transformation, String> {
    let kind = match c.next().ok_or("ended early".to_string())? {
        b'm' => TransformationKind::Translate,
        b'r' => TransformationKind::Rotate,
        b's' => TransformationKind::Scale,
        _ => return Err("not a transformation".to_string()),
    };

    let mut axes = TransformationAxes { x: false, y: false, z: false };

    loop {
        match c.next().ok_or("ended early".to_string())? {
            b'x' => axes.x = true,
            b'y' => axes.y = true,
            b'z' => axes.z = true,
            _ => break,
        }
    }

    let amount = c.float()?.ok_or("ended early".to_string())?;

    let interpolation = c.next().map(|l| match l {
        b'l' => Ok(InterpolationKind::Linear { duration: c.float()?.ok_or("early end".to_string())? }),
        b'c' => Ok(InterpolationKind::Continuous),
        b'o' => Ok(InterpolationKind::Oscillation { period: c.float()?.ok_or("early end".to_string())? }),
        _ => return Err("not an interpolation".to_string())
    }).unwrap_or(Ok(InterpolationKind::Instant))?;

    Ok(Transformation {
        kind,
        axes,
        amount,
        interpolation,
        time: 0.0,
    })
}

pub fn parse(input: &str) -> Result<(Option<u32>, CommandKind), String> {
    let mut c = Cursor::new(input);
    let targ = c.unsigned()?;

    let kind = match c.next().ok_or("ended early".to_string())? {
        b't' => CommandKind::Transform(parse_transformation(&mut c)?),
        b's' => CommandKind::Select,
        b'o' => CommandKind::Open,
        l => return Err(format!("unexpected token \'{}\'", l)),
    };

    Ok((targ, kind))
}

