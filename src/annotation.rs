use clap::ValueEnum;
use resvg::tiny_skia::Color;
use serde::Deserialize;

use crate::board::Square;

#[derive(Clone, Copy, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Classification {
    Brilliant,
    Great,
    Best,
    Excellent,
    Good,
    Book,
    Inaccuracy,
    Mistake,
    Miss,
    Blunder,
}

impl Classification {
    pub fn color(self) -> Color {
        let rgb: u32 = match self {
            Self::Brilliant => 0x005c_a797,
            Self::Great => 0x0081_94a5,
            Self::Best | Self::Excellent => 0x0086_a06a,
            Self::Good => 0x0090_a07f,
            Self::Book => 0x00b0_9782,
            Self::Inaccuracy => 0x00c1_a85c,
            Self::Mistake => 0x00c5_9770,
            Self::Miss => 0x00c5_8078,
            Self::Blunder => 0x00b2_574d,
        };
        let [_, red, green, blue] = rgb.to_be_bytes();
        Color::from_rgba8(red, green, blue, 255)
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Brilliant => include_str!("../assets/annotations/brilliant.svg"),
            Self::Great => include_str!("../assets/annotations/great.svg"),
            Self::Best => include_str!("../assets/annotations/best.svg"),
            Self::Excellent => include_str!("../assets/annotations/excellent.svg"),
            Self::Good => include_str!("../assets/annotations/good.svg"),
            Self::Book => include_str!("../assets/annotations/book.svg"),
            Self::Inaccuracy => include_str!("../assets/annotations/inaccuracy.svg"),
            Self::Mistake => include_str!("../assets/annotations/mistake.svg"),
            Self::Miss => include_str!("../assets/annotations/miss.svg"),
            Self::Blunder => include_str!("../assets/annotations/blunder.svg"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Annotation {
    pub start: Square,
    pub end: Square,
    pub classification: Classification,
}

impl Annotation {
    pub fn new(
        start: Option<&str>,
        end: Option<&str>,
        classification: Option<Classification>,
    ) -> Result<Option<Self>, String> {
        match (start, end, classification) {
            (None, None, None) => Ok(None),
            (Some(start), Some(end), Some(classification)) => Ok(Some(Self {
                start: Square::parse(start).map_err(|error| format!("start: {error}"))?,
                end: Square::parse(end).map_err(|error| format!("end: {error}"))?,
                classification,
            })),
            _ => Err("start, end, and annotation must be provided together".into()),
        }
    }
}
