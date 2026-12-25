use clap::ValueEnum;
use serde::Deserialize;

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub type Position = [[Option<u8>; 8]; 8];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Square {
    pub file: usize,
    pub rank: usize,
}

impl Square {
    pub const fn is_dark(self) -> bool {
        (self.file + self.rank).is_multiple_of(2)
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match *value.as_bytes() {
            [file @ b'a'..=b'h', rank @ b'1'..=b'8'] => Ok(Self {
                file: usize::from(file - b'a'),
                rank: usize::from(rank - b'1'),
            }),
            _ => Err(format!("invalid square {value:?}; expected a1–h8")),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Perspective {
    #[default]
    White,
    Black,
}

impl Perspective {
    // This transform also maps display coordinates back to chess coordinates.
    const fn orient(self, file: usize, rank: usize) -> (usize, usize) {
        match self {
            Self::White => (file, 7 - rank),
            Self::Black => (7 - file, rank),
        }
    }
}

pub struct Area {
    pub size: usize,
    perspective: Perspective,
    left: usize,
    top: usize,
}

impl Area {
    pub fn new(
        size: usize,
        perspective: Perspective,
        top_left: Option<&str>,
    ) -> Result<Self, String> {
        if !(1..=8).contains(&size) {
            return Err(format!("size must be between 1 and 8, got {size}"));
        }

        let (left, top) = match top_left {
            Some(value) if size < 8 => {
                let square = Square::parse(value).map_err(|error| format!("top-left: {error}"))?;
                let (left, top) = perspective.orient(square.file, square.rank);
                if left + size > 8 || top + size > 8 {
                    return Err(format!(
                        "{size}×{size} crop from {value} exceeds the board from the {perspective:?} perspective"
                    ));
                }
                (left, top)
            }
            _ => (0, 0),
        };
        Ok(Self {
            size,
            perspective,
            left,
            top,
        })
    }

    pub fn center(&self, square: Square) -> (f32, f32) {
        let (column, row) = self.perspective.orient(square.file, square.rank);
        let offset = |index: usize, origin: usize| {
            let delta = i16::try_from(index).unwrap() - i16::try_from(origin).unwrap();
            f32::from(delta) + 0.5
        };
        (offset(column, self.left), offset(row, self.top))
    }

    pub const fn square(&self, column: usize, row: usize) -> Square {
        let (file, rank) = self.perspective.orient(self.left + column, self.top + row);
        Square { file, rank }
    }
}

pub fn parse_fen(fen: &str) -> Result<Position, String> {
    let fields: Vec<_> = fen.split_ascii_whitespace().collect();
    let [placement, side, castling, en_passant, halfmove, fullmove] = fields.as_slice() else {
        return Err("FEN must have six fields".into());
    };

    let en_passant_rank = match *side {
        "w" => 5,
        "b" => 2,
        _ => return Err("invalid active color in FEN; expected w or b".into()),
    };
    let canonical_castling: String = "KQkq".chars().filter(|&c| castling.contains(c)).collect();
    if *castling != "-" && *castling != canonical_castling {
        return Err("invalid castling rights in FEN".into());
    }
    if *en_passant != "-"
        && !Square::parse(en_passant).is_ok_and(|square| square.rank == en_passant_rank)
    {
        return Err("invalid en passant target in FEN".into());
    }
    if !halfmove.bytes().all(|byte| byte.is_ascii_digit()) || halfmove.parse::<u32>().is_err() {
        return Err("invalid halfmove clock in FEN".into());
    }
    if !fullmove.bytes().all(|byte| byte.is_ascii_digit())
        || !fullmove.parse::<u32>().is_ok_and(|number| number > 0)
    {
        return Err("invalid fullmove number in FEN".into());
    }

    let ranks: Vec<_> = placement.split('/').collect();
    if ranks.len() != 8 {
        return Err("FEN placement must have eight ranks".into());
    }

    let mut position = [[None; 8]; 8];
    for (rank, row) in ranks.into_iter().rev().enumerate() {
        if row
            .as_bytes()
            .windows(2)
            .any(|pair| pair.iter().all(u8::is_ascii_digit))
        {
            return Err(format!(
                "consecutive empty-square counts on FEN rank {}",
                rank + 1
            ));
        }
        let mut file = 0;
        for byte in row.bytes() {
            match byte {
                b'1'..=b'8' => file += usize::from(byte - b'0'),
                b'p' | b'n' | b'b' | b'r' | b'q' | b'k' | b'P' | b'N' | b'B' | b'R' | b'Q'
                | b'K'
                    if file < 8 =>
                {
                    position[rank][file] = Some(byte);
                    file += 1;
                }
                _ => return Err(format!("invalid FEN placement on rank {}", rank + 1)),
            }
        }
        if file != 8 {
            return Err(format!("FEN rank {} must describe eight squares", rank + 1));
        }
    }

    Ok(position)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fen_validates_all_six_fields() {
        for fen in [
            "8/8/8/8/8/8/8/8 w Kq e6 0 1",
            "8/8/8/8/8/8/8/8 b - a3 12 27",
        ] {
            assert!(parse_fen(fen).is_ok(), "{fen}");
        }
        for fen in [
            "8/8/8/8/8/8/8 w - - 0 1",
            "8/8/8/8/8/8/8/44 w - - 0 1",
            "8/8/8/8/8/8/8/7 w - - 0 1",
            "8/8/8/8/8/8/8/7x w - - 0 1",
            "8/8/8/8/8/8/8/8 x - - 0 1",
            "8/8/8/8/8/8/8/8 w KK - 0 1",
            "8/8/8/8/8/8/8/8 b - a6 0 1",
            "8/8/8/8/8/8/8/8 w - - -1 1",
            "8/8/8/8/8/8/8/8 w - - 0 0",
        ] {
            assert!(parse_fen(fen).is_err(), "{fen}");
        }
    }
}
