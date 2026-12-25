mod annotation;
mod arrow;
mod board;
mod render;

use std::{fs, path::PathBuf, process::ExitCode};

use clap::{Args, Parser};
use serde::Deserialize;

#[derive(Parser)]
#[command(version, about = "Render a chess position as a square PNG or SVG")]
struct Cli {
    /// Read options from a TOML file. CLI options take priority.
    #[arg(short, long, value_name = "PATH")]
    config: Option<PathBuf>,

    #[command(flatten)]
    options: Options,
}

#[derive(Args, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Options {
    /// Image width in pixels, from the number of squares per side to 16384 (default: 1920).
    #[arg(long)]
    width: Option<u32>,

    /// Number of squares per side, 1–8 (default: 8).
    #[arg(long)]
    size: Option<usize>,

    /// View the board from White or Black (default: white).
    #[arg(long, value_enum)]
    perspective: Option<board::Perspective>,

    /// Top-left square of the crop (default: a8 for white, h1 for black).
    /// Ignored for a full board.
    #[arg(long, value_name = "SQUARE")]
    top_left: Option<String>,

    /// Dark square color (default: #696865).
    #[arg(long, value_name = "#RRGGBB")]
    dark_color: Option<String>,

    /// Light square color (default: #8a8987).
    #[arg(long, value_name = "#RRGGBB")]
    light_color: Option<String>,

    /// Draw rank and file labels (default: true).
    #[arg(long, value_name = "BOOL")]
    coordinates: Option<bool>,

    /// Six-field FEN (default: starting position).
    #[arg(long)]
    fen: Option<String>,

    /// Output path (.svg for SVG, otherwise PNG, default: board.png).
    #[arg(short, long, value_name = "PATH")]
    output: Option<PathBuf>,

    /// Highlight one move, e.g. e2e4 or e2e4:brilliant.
    #[arg(long, value_name = "UCI[:ANNOTATION]")]
    r#move: Option<String>,

    /// Draw an arrow. Use :mirror for short leg first on knight moves. Repeat for multiple arrows.
    #[arg(long = "arrow", value_name = "FROMTO[:COLOR][:mirror]")]
    arrows: Vec<String>,
}

fn run(cli: Cli) -> Result<(), String> {
    let file = match cli.config {
        Some(path) => {
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            toml::from_str::<Options>(&text)
                .map_err(|error| format!("{}: {error}", path.display()))?
        }
        None => Options::default(),
    };

    let args = cli.options;
    let arrows = if args.arrows.is_empty() {
        file.arrows
    } else {
        args.arrows
    };
    let arrows = arrows
        .iter()
        .map(|value| arrow::Arrow::parse(value))
        .collect::<Result<Vec<_>, _>>()?;
    let annotation = args
        .r#move
        .or(file.r#move)
        .as_deref()
        .map(annotation::Annotation::parse)
        .transpose()?;

    let width = args.width.or(file.width).unwrap_or(1920);
    let size = args.size.or(file.size).unwrap_or(8);
    let area = board::Area::new(
        size,
        args.perspective.or(file.perspective).unwrap_or_default(),
        args.top_left.or(file.top_left).as_deref(),
    )?;
    let fen = args.fen.or(file.fen);
    let position = board::parse_fen(fen.as_deref().unwrap_or(board::START_FEN))?;
    let dark = args.dark_color.or(file.dark_color);
    let light = args.light_color.or(file.light_color);
    let colors = render::Colors::new(
        dark.as_deref().unwrap_or("#696865"),
        light.as_deref().unwrap_or("#8a8987"),
    )?;

    let coordinates = args.coordinates.or(file.coordinates).unwrap_or(true);
    let output = args
        .output
        .or(file.output)
        .unwrap_or_else(|| PathBuf::from("board.png"));
    render::draw(
        &output,
        width,
        &area,
        &position,
        &colors,
        &render::Overlay {
            coordinates,
            annotation,
            arrows: &arrows,
        },
    )
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
