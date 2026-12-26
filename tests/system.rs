use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};

const EMPTY: &str = "8/8/8/8/8/8/8/8 w - - 0 1";

// Isolate default output paths even when cargo runs tests concurrently.
struct Run(PathBuf);

impl Run {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "chessart-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn invoke(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_chessart"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.invoke(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn png(&self, args: &[&str]) -> Pixmap {
        let path = self.0.join("board.png");
        if path.exists() {
            fs::remove_file(&path).unwrap();
        }
        self.ok(args);
        Pixmap::load_png(path).unwrap()
    }

    fn empty_board(&self, args: &[&str]) -> Pixmap {
        self.png(
            &[
                &["--fen", EMPTY, "--coordinates", "false", "--width", "320"][..],
                args,
            ]
            .concat(),
        )
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rgb(image: &Pixmap, x: u32, y: u32) -> [u8; 3] {
    let p = image.pixel(x, y).unwrap();
    assert_eq!(p.alpha(), 255);
    [p.red(), p.green(), p.blue()]
}

#[test]
fn cli_help_and_version() {
    let run = Run::new();
    let help = run.ok(&["--help"]);
    for option in [
        "--config",
        "--move",
        "--arrow",
        ":mirror",
        "--output",
        "--fen",
        "--perspective",
    ] {
        assert!(help.contains(option), "{option}");
    }
    for old in ["--start", "--end", "--annotation"] {
        assert!(!help.contains(old), "{old}");
    }
    assert_eq!(
        run.ok(&["-V"]).trim(),
        concat!("chessart ", env!("CARGO_PKG_VERSION"))
    );
    assert!(fs::read_dir(&run.0).unwrap().next().is_none());
}

#[test]
fn default_output_has_starting_position_and_coordinates() {
    let run = Run::new();
    let board = run.png(&[]);
    assert_eq!((board.width(), board.height()), (1920, 1920));
    let bare = run.png(&["--coordinates", "false"]);
    for row in 0..8 {
        for col in 0..8 {
            let x = col * 240;
            let y = row * 240;
            let bg = rgb(&bare, x, y);
            let occupied = (60..180).any(|dy| rgb(&bare, x + 120, y + dy) != bg);
            assert_eq!(occupied, !(2..6).contains(&row), "cell {col},{row}");
        }
    }
    for (x, y) in [(0, 720), (900, 1860)] {
        assert!(
            (0..60)
                .any(|dy| (0..60)
                    .any(|dx| rgb(&board, x + dx, y + dy) != rgb(&bare, x + dx, y + dy)))
        );
    }
}

#[test]
fn black_crop_flips_position_and_fills_odd_width() {
    let run = Run::new();
    let image = run.png(&[
        "--fen",
        "8/8/8/8/8/8/6P1/8 w - - 0 1",
        "--size",
        "2",
        "--top-left",
        "h1",
        "--perspective",
        "black",
        "--width",
        "101",
        "--dark-color",
        "#123456",
        "--light-color",
        "#abcdef",
        "--coordinates",
        "false",
    ]);
    assert_eq!(image.width(), 101);
    for y in 0..101 {
        for x in 0..101 {
            let pixel = rgb(&image, x, y);
            if x < 50 || y < 50 {
                let expected = if x < 50 && y < 50 {
                    [171, 205, 239]
                } else {
                    [18, 52, 86]
                };
                assert_eq!(pixel, expected);
            }
        }
    }
    assert_ne!(rgb(&image, 75, 75), [171, 205, 239]);
}

#[test]
fn move_highlights_two_squares_and_only_classified_moves_have_badges() {
    let run = Run::new();
    let base = run.empty_board(&[]);
    let plain = run.empty_board(&["--move", "e2e4"]);
    let marked = run.empty_board(&["--move", "e2e4:brilliant"]);
    for y in 0..320 {
        for x in 0..320 {
            let expected = if x / 40 == 4 && matches!(y / 40, 4 | 6) {
                [192, 183, 100]
            } else {
                rgb(&base, x, y)
            };
            assert_eq!(rgb(&plain, x, y), expected);
        }
    }
    for y in [180, 260] {
        assert_eq!(rgb(&marked, 180, y), [92, 167, 151]);
    }
    // The destination badge extends above e4. The origin has no badge.
    assert_ne!(rgb(&marked, 197, 158), rgb(&base, 197, 158));
    assert_eq!(rgb(&marked, 197, 238), rgb(&base, 197, 238));
}

#[test]
fn knight_arrows_turn_at_the_expected_square() {
    let run = Run::new();
    let base = run.empty_board(&[]);
    let default_color = run.empty_board(&["--arrow", "g1f3:mirror"]);
    let yellow = run.empty_board(&["--arrow", "g1f3:yellow:mirror"]);
    assert!(default_color == yellow);
    // Each square is 40px. Sample the centers of both possible bends.
    for (arrow, long, short) in [
        ("g1f3", (260, 220), (220, 300)),
        ("d4f5", (220, 180), (140, 140)),
    ] {
        for (suffix, bend, unused) in [("", long, short), (":mirror", short, long)] {
            let img = run.empty_board(&["--arrow", &format!("{arrow}:blue{suffix}")]);
            let pixel = rgb(&img, bend.0, bend.1);
            assert!(pixel[2] > pixel[0], "{arrow}{suffix}");
            assert_eq!(
                rgb(&img, unused.0, unused.1),
                rgb(&base, unused.0, unused.1)
            );
        }
    }
}

#[test]
fn cli_overrides_toml_and_replaces_the_whole_arrow_list() {
    let run = Run::new();
    fs::write(
        run.0.join("board.toml"),
        r#"
width = 120
coordinates = false
move = "e2e4:good"
arrows = ["b1c3:mirror"]
output = "config.png"
"#,
    )
    .unwrap();
    run.ok(&["-c", "board.toml"]);
    let configured = Pixmap::load_png(run.0.join("config.png")).unwrap();
    let direct = run.png(&[
        "--width",
        "120",
        "--coordinates",
        "false",
        "--move",
        "e2e4:good",
        "--arrow",
        "b1c3:mirror",
    ]);
    assert!(configured == direct);
    let args = [
        "--width",
        "256",
        "--move",
        "e7e8q",
        "--arrow",
        "g1f3:blue:mirror",
        "--arrow",
        "e2e4:red",
    ];
    let combined = run.png(&[&["--config", "board.toml", "-o", "board.png"][..], &args].concat());
    let expected = run.png(&[&["--coordinates", "false"][..], &args].concat());
    assert!(combined == expected);
    let [red, green, _] = rgb(&combined, 144, 176);
    assert!(red > green + 50);
    let [red, _, blue] = rgb(&combined, 176, 240);
    assert!(blue > red + 50);
}

#[test]
fn svg_example_renders_like_png() {
    let run = Run::new();
    let config = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/21...Nxf3.toml");
    let png = run.png(&["-c", config, "--width", "360"]);
    run.ok(&["-c", config, "--width", "360", "-o", "board.SVG"]);
    let bytes = fs::read(run.0.join("board.SVG")).unwrap();
    let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default()).unwrap();
    assert_eq!(tree.size().width(), png.width() as f32);
    assert_eq!(tree.size().height(), png.height() as f32);
    let mut svg = Pixmap::new(360, 360).unwrap();
    resvg::render(&tree, Transform::identity(), &mut svg.as_mut());
    // Allow small rounding differences from serializing SVG transforms.
    let changed = png
        .data()
        .iter()
        .zip(svg.data())
        .filter(|(a, b)| a.abs_diff(**b) > 4)
        .count();
    assert!(
        changed < png.data().len() / 1000,
        "{changed} channels differ by more than 4"
    );
}

#[test]
fn invalid_input_reports_the_problem_without_writing_output() {
    let run = Run::new();
    fs::write(run.0.join("bad.toml"), "unknown = true").unwrap();
    for (args, code, message) in [
        (&["--move", "a2a3", "--move", "b2b3"][..], 2, "--move"),
        (&["--start", "a2"], 2, "--start"),
        (&["--perspective", "north"], 2, "north"),
        (&["--size", "0"], 1, "size"),
        (&["--width", "7"], 1, "width"),
        (&["--width", "16385"], 1, "width"),
        (&["--size", "3", "--top-left", "g2"], 1, "crop"),
        (&["--dark-color", "#xyz"], 1, "dark-color"),
        (&["--fen", "8/8/8"], 1, "FEN"),
        (&["--move", "e2e4:good:best"], 1, "good:best"),
        (&["--arrow", "a1a1"], 1, "different squares"),
        (&["--arrow", "e2e4:purple"], 1, "color"),
        (&["-c", "bad.toml"], 1, "unknown"),
        (&["-c", "missing.toml"], 1, "missing.toml"),
        (&["-o", "missing/board.png"], 1, "error:"),
    ] {
        let out = run.invoke(args);
        let error = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {error}");
        assert!(error.contains(message), "{args:?}: {error}");
        assert!(out.stdout.is_empty());
        assert!(!run.0.join("board.png").exists());
    }
}

#[test]
fn all_classifications_draw_inside_a_single_square_crop() {
    let run = Run::new();
    for (name, color) in [
        ("brilliant", [92, 167, 151]),
        ("great", [129, 148, 165]),
        ("tricky", [130, 120, 190]),
        ("forced", [144, 164, 138]),
        ("best", [134, 160, 106]),
        ("excellent", [134, 160, 106]),
        ("good", [144, 160, 127]),
        ("book", [176, 151, 130]),
        ("inaccuracy", [193, 168, 92]),
        ("mistake", [197, 151, 112]),
        ("miss", [197, 128, 120]),
        ("blunder", [178, 87, 77]),
    ] {
        let image = run.empty_board(&[
            "--size",
            "1",
            "--top-left",
            "e4",
            "--move",
            &format!("e2e4:{name}"),
        ]);
        assert_eq!(rgb(&image, 160, 160), color, "{name}");
        // An inset badge occupies the top-right 36% of the only visible cell.
        assert_ne!(rgb(&image, 245, 75), color, "{name}");
    }
    let origin = run.empty_board(&["--size", "1", "--top-left", "e2", "--move", "e2e4:best"]);
    assert!(origin.pixels().iter().all(|p| *p == origin.pixels()[0]));
}
