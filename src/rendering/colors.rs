#![allow(dead_code)]
use crate::rendering::character::TextColor;

pub const WHITE: TextColor = TextColor::from([255; 3]);
pub const RED: TextColor = TextColor::from([255, 0, 0]);
pub const GREEN: TextColor = TextColor::from([0, 255, 0]);
pub const BLUE: TextColor = TextColor::from([0, 0, 255]);
