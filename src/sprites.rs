//! Pixel-art sprite data and a tiny pixel-grid renderer.
//!
//! Every sprite is described as ASCII art: `X` is a lit pixel, anything else
//! (usually `.`) is transparent.

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlienKind {
    Squid,
    Crab,
    Octopus,
}

pub const SQUID: [&[&str]; 2] = [
    &[
        "..XXXX..", ".XXXXXX.", "XX.XX.XX", "XXXXXXXX", ".X.XX.X.", "X.X..X.X", ".X....X.",
        "..X..X..",
    ],
    &[
        "..XXXX..", ".XXXXXX.", "XX.XX.XX", "XXXXXXXX", "..X..X..", ".X.XX.X.", "X......X",
        ".X....X.",
    ],
];

pub const CRAB: [&[&str]; 2] = [
    &[
        "..X.....X..",
        "...X...X...",
        "..XXXXXXX..",
        ".XX.XXX.XX.",
        "XXXXXXXXXXX",
        "X.XXXXXXX.X",
        "X.X.....X.X",
        "...XX.XX...",
    ],
    &[
        "..X.....X..",
        "X..X...X..X",
        "X.XXXXXXX.X",
        "XXX.XXX.XXX",
        "XXXXXXXXXXX",
        ".XXXXXXXXX.",
        "..X.....X..",
        ".X.......X.",
    ],
];

pub const OCTOPUS: [&[&str]; 2] = [
    &[
        "....XXXX....",
        ".XXXXXXXXXX.",
        "XXXXXXXXXXXX",
        "XXX..XX..XXX",
        "XXXXXXXXXXXX",
        "...XX..XX...",
        "..XX.XX.XX..",
        "XX........XX",
    ],
    &[
        "....XXXX....",
        ".XXXXXXXXXX.",
        "XXXXXXXXXXXX",
        "XXX..XX..XXX",
        "XXXXXXXXXXXX",
        "..XXX..XXX..",
        ".XX..XX..XX.",
        "..XX....XX..",
    ],
];

pub const PLAYER: &[&str] = &[
    "......X......",
    ".....XXX.....",
    ".....XXX.....",
    ".XXXXXXXXXXX.",
    "XXXXXXXXXXXXX",
    "XXXXXXXXXXXXX",
    "XXXXXXXXXXXXX",
    "XX.XXXXXXX.XX",
];

pub const UFO: &[&str] = &[
    ".....XXXXXX.....",
    "...XXXXXXXXXX...",
    "..XXXXXXXXXXXX..",
    ".XX.XX.XX.XX.XX.",
    "XXXXXXXXXXXXXXXX",
    "..XXX..XX..XXX..",
    "...X........X...",
];

pub const BOMB: &[&str] = &[".X.", "XXX", ".X.", "XXX", "X.X"];

pub fn invader(kind: AlienKind, frame: usize) -> &'static [&'static str] {
    let frames = match kind {
        AlienKind::Squid => &SQUID,
        AlienKind::Crab => &CRAB,
        AlienKind::Octopus => &OCTOPUS,
    };
    frames[frame % 2]
}

pub fn pattern_width(pattern: &[&str], px: f32) -> f32 {
    pattern.first().map_or(0.0, |row| row.len() as f32 * px)
}

pub fn pattern_height(pattern: &[&str], px: f32) -> f32 {
    pattern.len() as f32 * px
}

pub fn draw_pixels(pattern: &[&str], x: f32, y: f32, px: f32, color: Color) {
    for (row, line) in pattern.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            if ch != b' ' && ch != b'.' {
                draw_rectangle(x + col as f32 * px, y + row as f32 * px, px, px, color);
            }
        }
    }
}
