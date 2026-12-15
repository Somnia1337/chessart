# chessart

把 FEN 局面渲染为国际象棋棋盘图。指定 `-o board.svg` 可导出 SVG，默认生成 `board.png`。支持裁剪、黑白视角和走棋评注。

```sh
cargo run --release -- -o examples/default.png
cargo run --release -- -c examples/21...Nxf3.toml -o examples/21...Nxf3.png
```

| default.png | 21...Nxf3.png |
| :---: | :---: |
| <img src="examples/default.png" alt="default.png" width="480"> | <img src="examples/21...Nxf3.png" alt="21...Nxf3.png" width="480"> |

参数列表：

```
Render a chess position as a square PNG or SVG

Usage: chessart [OPTIONS]

Options:
  -c, --config <PATH>              Read options from a TOML file. CLI options take priority
      --width <WIDTH>              Image width in pixels, from the number of squares per side to 16384 (default: 1920)
      --size <SIZE>                Number of squares per side, 1–8 (default: 8)
      --perspective <PERSPECTIVE>  View the board from White or Black (default: white) [possible values: white, black]
      --top-left <SQUARE>          Top-left square of the crop (default: a8 for white, h1 for black). Ignored for a full board
      --dark-color <#RRGGBB>       Dark square color (default: #696865)
      --light-color <#RRGGBB>      Light square color (default: #8a8987)
      --coordinates <BOOL>         Draw rank and file labels (default: true) [possible values: true, false]
      --fen <FEN>                  Six-field FEN (default: starting position)
  -o, --output <PATH>              Output path (.svg for SVG, otherwise PNG, default: board.png)
      --start <SQUARE>             Annotated move's starting square. Set together with end and annotation
      --end <SQUARE>               Annotated move's destination square. Place the badge on this square
      --annotation <ANNOTATION>    Chess.com classification for the move [possible values: brilliant, great, best, excellent, good, book, inaccuracy, mistake, miss, blunder]
      --arrow <FROMTO[:COLOR]>     Draw an arrow, e.g. e2e4 or g1f3:blue. Repeat for multiple arrows
  -h, --help                       Print help
  -V, --version                    Print version
```
