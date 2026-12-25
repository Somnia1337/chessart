use std::fmt::Write;

use crate::board::{Area, Square};

pub struct Arrow {
    start: Square,
    end: Square,
    color: &'static str,
    mirror: bool,
}

impl Arrow {
    pub fn parse(value: &str) -> Result<Self, String> {
        let base = value.strip_suffix(":mirror");
        let mirror = base.is_some();
        let base = base.unwrap_or(value);
        let (squares, color) = base.split_once(':').unwrap_or((base, "yellow"));
        let (start, end) = squares
            .split_at_checked(2)
            .ok_or_else(|| format!("invalid arrow {value:?}; expected FROMTO[:COLOR][:mirror]"))?;
        let start = Square::parse(start)?;
        let end = Square::parse(end)?;
        if start == end {
            return Err(format!(
                "arrow {value:?} must connect two different squares"
            ));
        }
        let color = match color {
            "yellow" => "#ffaa00",
            "red" => "#f8553f",
            "blue" => "#48c1f9",
            "green" => "#9fcf3f",
            _ => {
                return Err(format!(
                    "invalid arrow color {color:?}; expected yellow, red, blue or green"
                ));
            }
        };
        Ok(Self {
            start,
            end,
            color,
            mirror,
        })
    }

    pub fn append_svg(&self, svg: &mut String, area: &Area) {
        let (x, y) = area.center(self.start);
        let (tx, ty) = area.center(self.end);
        let (dx, dy) = (tx - x, ty - y);
        // Local +Y follows the first leg. Mirror local X for left/right turns.
        let (angle, turn) = match (
            self.start.file.abs_diff(self.end.file),
            self.start.rank.abs_diff(self.end.rank),
            self.mirror,
        ) {
            (2, 1, false) | (1, 2, true) => (-90.0 * dx.signum(), -(dx * dy).signum()),
            (1, 2, false) | (2, 1, true) => {
                (if dy > 0.0 { 0.0 } else { 180.0 }, (dx * dy).signum())
            }
            _ => ((-dx).atan2(dy).to_degrees(), 0.0),
        };
        // Chess.com uses 12.5 SVG units per square and 0.8 × 0.8 opacity.
        let points = if turn == 0.0 {
            let length = dx.hypot(dy);
            let neck = length - 0.36;
            format!(
                "-0.11,0.36 -0.11,{neck} -0.26,{neck} 0,{length} 0.26,{neck} 0.11,{neck} 0.11,0.36"
            )
        } else if self.mirror {
            "-0.11,0.36 -0.11,1.11 1.64,1.11 1.64,1.26 2,1 1.64,0.74 1.64,0.89 0.11,0.89 0.11,0.36"
                .to_owned()
        } else {
            "-0.11,0.36 -0.11,2.11 0.64,2.11 0.64,2.26 1,2 0.64,1.74 0.64,1.89 0.11,1.89 0.11,0.36"
                .to_owned()
        };
        let scale = if turn < 0.0 { -1 } else { 1 };
        write!(
            svg,
            r#"<polygon transform="translate({x} {y}) rotate({angle}) scale({scale} 1)" points="{points}" fill="{}" fill-opacity="0.64"/>"#,
            self.color,
        ).expect("writing to String is infallible");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(value: &str) -> String {
        let area = Area::new(8, Default::default(), None).unwrap();
        let mut svg = String::new();
        Arrow::parse(value).unwrap().append_svg(&mut svg, &area);
        svg
    }

    #[test]
    fn other_arrows_ignore_mirror() {
        for value in ["e2e4", "a1h8:red", "d4g5:green"] {
            assert_eq!(svg(value), svg(&format!("{value}:mirror")));
        }
    }
}
