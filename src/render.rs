use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

use resvg::{
    tiny_skia::{Color, Paint, Pixmap, Rect, Transform},
    usvg,
};

use crate::annotation::Annotation;
use crate::arrow::Arrow;
use crate::board::{Area, Position, Square};

const COORDINATE_GLYPHS: &str = include_str!("../assets/coordinates/glyphs.svg");

// Staunty pieces use a 50-unit canvas and a 27.2-unit baseline on most pieces.
const PAWN_SCALE: f32 = 27.2 / 25.706;

const PIECES: [(u8, &str); 12] = [
    (b'P', include_str!("../assets/pieces/staunty/wP.svg")),
    (b'N', include_str!("../assets/pieces/staunty/wN.svg")),
    (b'B', include_str!("../assets/pieces/staunty/wB.svg")),
    (b'R', include_str!("../assets/pieces/staunty/wR.svg")),
    (b'Q', include_str!("../assets/pieces/staunty/wQ.svg")),
    (b'K', include_str!("../assets/pieces/staunty/wK.svg")),
    (b'p', include_str!("../assets/pieces/staunty/bP.svg")),
    (b'n', include_str!("../assets/pieces/staunty/bN.svg")),
    (b'b', include_str!("../assets/pieces/staunty/bB.svg")),
    (b'r', include_str!("../assets/pieces/staunty/bR.svg")),
    (b'q', include_str!("../assets/pieces/staunty/bQ.svg")),
    (b'k', include_str!("../assets/pieces/staunty/bK.svg")),
];

pub struct Colors {
    dark: Color,
    light: Color,
}

impl Colors {
    pub fn new(dark: &str, light: &str) -> Result<Self, String> {
        Ok(Self {
            dark: parse_hex(dark).map_err(|error| format!("dark-color: {error}"))?,
            light: parse_hex(light).map_err(|error| format!("light-color: {error}"))?,
        })
    }

    const fn at(&self, square: Square) -> Color {
        if square.is_dark() {
            self.dark
        } else {
            self.light
        }
    }
}

fn parse_hex(value: &str) -> Result<Color, String> {
    if let Some(hex) = value.strip_prefix('#')
        && hex.len() == 6
        && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        let rgb = u32::from_str_radix(hex, 16).expect("six hex digits fit in u32");
        let [_, red, green, blue] = rgb.to_be_bytes();
        return Ok(Color::from_rgba8(red, green, blue, 255));
    }
    Err(format!("invalid color {value:?}; expected #RRGGBB"))
}

enum Canvas {
    Png(Pixmap),
    Svg(String),
}

impl Canvas {
    fn new(output: &Path, width: u16) -> Result<Self, String> {
        let canvas = if output
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
        {
            Self::Svg(format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{width}" viewBox="0 0 {width} {width}">"#
            ))
        } else {
            Self::Png(
                Pixmap::new(u32::from(width), u32::from(width))
                    .ok_or("could not allocate image")?,
            )
        };
        Ok(canvas)
    }

    fn fill_square(&mut self, rect: Rect, color: Color) {
        match self {
            Self::Png(image) => {
                let mut paint = Paint::default();
                paint.set_color(color);
                image.fill_rect(rect, &paint, Transform::identity(), None);
            }
            Self::Svg(svg) => {
                let rgb = color.to_color_u8();
                writeln!(
                    svg,
                    r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#{:02x}{:02x}{:02x}"/>"##,
                    rect.left(),
                    rect.top(),
                    rect.width(),
                    rect.height(),
                    rgb.red(),
                    rgb.green(),
                    rgb.blue()
                )
                .expect("writing to String is infallible");
            }
        }
    }

    fn render(&mut self, tree: &usvg::Tree, transform: Transform) {
        match self {
            Self::Png(image) => resvg::render(tree, transform, &mut image.as_mut()),
            Self::Svg(svg) => {
                let Transform { sx, sy, tx, ty, .. } = transform;
                writeln!(
                    svg,
                    r#"<g transform="translate({tx} {ty}) scale({sx} {sy})">{}</g>"#,
                    tree.to_string(&usvg::WriteOptions::default())
                )
                .expect("writing to String is infallible");
            }
        }
    }

    fn save(self, output: &Path) -> Result<(), String> {
        match self {
            Self::Png(image) => image.save_png(output).map_err(|error| error.to_string()),
            Self::Svg(mut svg) => {
                svg.push_str("</svg>\n");
                fs::write(output, svg).map_err(|error| error.to_string())
            }
        }
        .map_err(|error| format!("{}: {error}", output.display()))
    }
}

pub struct Overlay<'a> {
    pub coordinates: bool,
    pub annotation: Option<Annotation>,
    pub arrows: &'a [Arrow],
}

impl Overlay<'_> {
    fn render(
        &self,
        image: &mut Canvas,
        area: &Area,
        width: u16,
        size: u16,
        labels: &str,
    ) -> Result<(), String> {
        if self.coordinates || !self.arrows.is_empty() {
            let glyphs = if self.coordinates {
                COORDINATE_GLYPHS
            } else {
                ""
            };
            let mut svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{width}">{glyphs}{labels}"#
            );
            let cell = f32::from(width) / f32::from(size);
            write!(svg, r#"<g transform="scale({cell})">"#)
                .expect("writing to String is infallible");
            for arrow in self.arrows {
                arrow.append_svg(&mut svg, area);
            }
            svg.push_str("</g></svg>");
            let tree = usvg::Tree::from_str(&svg, &usvg::Options::default())
                .map_err(|error| format!("could not render overlay: {error}"))?;
            image.render(&tree, Transform::identity());
        }
        Ok(())
    }
}

pub fn draw(
    output: &Path,
    width: u32,
    area: &Area,
    position: &Position,
    colors: &Colors,
    overlay: &Overlay<'_>,
) -> Result<(), String> {
    let size = u16::try_from(area.size).expect("board size is at most eight");
    let width = u16::try_from(width)
        .ok()
        .filter(|width| (size..=16_384).contains(width))
        .ok_or_else(|| format!("width must be between {size} and 16384 pixels, got {width}"))?;
    let mut image = Canvas::new(output, width)?;
    let options = usvg::Options::default();
    let pieces: BTreeMap<_, _> = PIECES
        .into_iter()
        .map(|(piece, svg)| {
            usvg::Tree::from_str(svg, &options)
                .map(|tree| (piece, tree))
                .map_err(|error| format!("invalid SVG for piece {}: {error}", char::from(piece)))
        })
        .collect::<Result<_, _>>()?;

    let mut labels = String::new();
    let mut badge = None;
    let piece_scale = f32::from(width) / f32::from(size) * 0.92 / 50.0;
    // Integer boundaries distribute leftover pixels without gaps.
    let boundary = |index| {
        let pixel = u32::from(width) * u32::from(index) / u32::from(size);
        f32::from(u16::try_from(pixel).expect("boundary is within the image"))
    };
    for row in 0..size {
        let top = boundary(row);
        let bottom = boundary(row + 1);
        let baseline = (bottom - top).mul_add(-0.132, bottom);
        for column in 0..size {
            let square = area.square(usize::from(column), usize::from(row));
            let left = boundary(column);
            let right = boundary(column + 1);
            let rect = Rect::from_ltrb(left, top, right, bottom).expect("non-empty square");
            let cell = rect.width().min(rect.height());
            let mut color = colors.at(square);
            if let Some(mark) = overlay.annotation {
                if square == mark.start || square == mark.end {
                    color = mark.classification.map_or_else(
                        || Color::from_rgba8(192, 183, 100, 255),
                        |kind| kind.color(),
                    );
                }
                if square == mark.end
                    && let Some(kind) = mark.classification
                {
                    badge = Some((kind.icon(), rect, row == 0 || column == size - 1));
                }
            }
            image.fill_square(rect, color);

            if let Some(piece) = position[square.rank][square.file] {
                let scale = if matches!(piece, b'P' | b'p') {
                    piece_scale * PAWN_SCALE
                } else {
                    piece_scale
                };
                draw_piece(&mut image, &pieces[&piece], rect, baseline, scale);
            }
            if overlay.coordinates {
                let ink = if square.is_dark() {
                    "#282f3f"
                } else {
                    "#667188"
                };
                let scale = cell * 0.19 / 2048.0; // Liberation Sans units per em.
                let inset = cell * 0.035;
                if column == 0 {
                    label(
                        &mut labels,
                        char::from(b"12345678"[square.rank]),
                        left + inset,
                        top + inset,
                        scale,
                        ink,
                    );
                }
                if row == size - 1 {
                    label(
                        &mut labels,
                        char::from(b"abcdefgh"[square.file]),
                        right - inset,
                        cell.mul_add(-0.055, bottom),
                        scale,
                        ink,
                    );
                }
            }
        }
    }

    overlay.render(&mut image, area, width, size, &labels)?;
    if let Some((icon, rect, edge)) = badge {
        draw_badge(&mut image, icon, rect, edge, &options)?;
    }
    image.save(output)
}

fn draw_piece(image: &mut Canvas, tree: &usvg::Tree, rect: Rect, baseline: f32, scale: f32) {
    let bounds = tree.root().abs_stroke_bounding_box();
    let x = (bounds.left() + bounds.right()).mul_add(-scale, rect.left() + rect.right()) / 2.0;
    let y = bounds.bottom().mul_add(-scale, baseline);
    let transform = Transform::from_row(scale, 0.0, 0.0, scale, x, y);
    image.render(tree, transform);
}

fn draw_badge(
    image: &mut Canvas,
    svg: &str,
    rect: Rect,
    edge: bool,
    options: &usvg::Options,
) -> Result<(), String> {
    let icon = usvg::Tree::from_str(svg, options)
        .map_err(|error| format!("could not parse annotation icon: {error}"))?;
    let cell = rect.width().min(rect.height());
    let size = cell * 0.36;
    let (x, y) = if edge {
        (rect.right() - size, rect.top())
    } else {
        (
            cell.mul_add(0.115, rect.right() - size),
            cell.mul_add(-0.13, rect.top()),
        )
    };
    let transform = Transform::from_row(
        size / icon.size().width(),
        0.0,
        0.0,
        size / icon.size().height(),
        x,
        y,
    );
    image.render(&icon, transform);
    Ok(())
}

fn label(svg: &mut String, character: char, x: f32, y: f32, scale: f32, ink: &str) {
    write!(
        svg,
        r##"<use href="#coord-{character}" transform="translate({x} {y}) scale({scale})" fill="{ink}"/>"##
    )
    .expect("writing to String is infallible");
}
