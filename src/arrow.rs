use std::fmt::Write;

use crate::board::{Area, Square};

pub struct Arrow {
    start: Square,
    end: Square,
    color: &'static str,
}

impl Arrow {
    pub fn parse(value: &str) -> Result<Self, String> {
        let (squares, color) = value.split_once(':').unwrap_or((value, "yellow"));
        let (start, end) = squares
            .split_at_checked(2)
            .ok_or_else(|| format!("invalid arrow {value:?}; expected e2e4 or e2e4:blue"))?;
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
        Ok(Self { start, end, color })
    }

    pub fn append_svg(&self, svg: &mut String, area: &Area) {
        let (x, y) = area.center(self.start);
        let (tx, ty) = area.center(self.end);
        let (dx, dy) = (tx - x, ty - y);
        // Local +Y follows the first leg. Mirror local X for left/right turns.
        let (angle, mirror) = match (
            self.start.file.abs_diff(self.end.file),
            self.start.rank.abs_diff(self.end.rank),
        ) {
            (2, 1) => (-90.0 * dx.signum(), -(dx * dy).signum()),
            (1, 2) => (if dy > 0.0 { 0.0 } else { 180.0 }, (dx * dy).signum()),
            _ => ((-dx).atan2(dy).to_degrees(), 0.0),
        };
        // Chess.com uses 12.5 SVG units per square and 0.8 × 0.8 opacity.
        let points = if mirror == 0.0 {
            let length = dx.hypot(dy);
            let neck = length - 0.36;
            format!(
                "-0.11,0.36 -0.11,{neck} -0.26,{neck} 0,{length} 0.26,{neck} 0.11,{neck} 0.11,0.36"
            )
        } else {
            "-0.11,0.36 -0.11,2.11 0.64,2.11 0.64,2.26 1,2 0.64,1.74 0.64,1.89 0.11,1.89 0.11,0.36"
                .to_owned()
        };
        let scale = if mirror < 0.0 { -1 } else { 1 };
        write!(
            svg,
            r#"<polygon transform="translate({x} {y}) rotate({angle}) scale({scale} 1)" points="{points}" fill="{}" fill-opacity="0.64"/>"#,
            self.color,
        ).expect("writing to String is infallible");
    }
}
