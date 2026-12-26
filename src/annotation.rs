use clap::ValueEnum;
use resvg::tiny_skia::Color;

use crate::board::Square;

#[derive(Clone, Copy, ValueEnum)]
pub enum Classification {
    Brilliant,
    Great,
    Tricky,
    Forced,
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
            Self::Tricky => 0x0082_78be,
            Self::Forced => 0x0090_a48a,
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
            Self::Tricky => include_str!("../assets/annotations/tricky.svg"),
            Self::Forced => include_str!("../assets/annotations/forced.svg"),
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
    pub classification: Option<Classification>,
}

impl Annotation {
    pub fn parse(value: &str) -> Result<Self, String> {
        let mut parts = value.splitn(2, ':');
        let uci = parts.next().unwrap();
        let invalid = || format!("invalid move {value:?}; expected UCI[:ANNOTATION]");
        let (squares, promotion) = uci.split_at_checked(4).ok_or_else(invalid)?;
        let (from, to) = squares.split_at_checked(2).ok_or_else(invalid)?;
        let start = Square::parse(from)?;
        let end = Square::parse(to)?;
        if start == end || !matches!(promotion, "" | "q" | "r" | "b" | "n") {
            return Err(invalid());
        }
        let classification = parts
            .next()
            .map(|name| Classification::from_str(name, false))
            .transpose()?;
        Ok(Self {
            start,
            end,
            classification,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_classification() {
        let plain = Annotation::parse("e2e4").unwrap();
        assert_eq!(plain.start, Square::parse("e2").unwrap());
        assert_eq!(plain.end, Square::parse("e4").unwrap());
        assert!(plain.classification.is_none());
        let promoted = Annotation::parse("e7e8q:brilliant").unwrap();
        assert!(matches!(
            promoted.classification,
            Some(Classification::Brilliant)
        ));
    }

    #[test]
    fn rejects_invalid_moves_and_multiple_annotations() {
        for value in [
            "",
            "e2",
            "e2e2",
            "e2e9",
            "e7e8k",
            "e2e4:",
            "e2e4:foo",
            "e2e4:good:best",
        ] {
            assert!(Annotation::parse(value).is_err(), "{value}");
        }
    }
}
