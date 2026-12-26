# chessart

[v0.4.0 更新记录](CHANGELOG.md#040---2026-12-26)

把 FEN 局面渲染为国际象棋棋盘图。指定 `-o board.svg` 可导出 SVG，默认生成 `board.png`。支持裁剪、黑白视角和走棋评注。

```sh
cargo run --release -- -o examples/default.png
cargo run --release -- -c examples/21...Nxf3.toml -o examples/21...Nxf3.png
```

| default.png | 21...Nxf3.png |
| :---: | :---: |
| <img src="examples/default.png" alt="default.png" width="480"> | <img src="examples/21...Nxf3.png" alt="21...Nxf3.png" width="480"> |

| [20...Qf8 · 镜像箭头](examples/20...Qf8.toml) | [30...Rff2 · 隐藏坐标](examples/30...Rff2.toml) |
| :---: | :---: |
| <img src="examples/20...Qf8.png" alt="黑后退至 f8，显示四条马步箭头" width="480"> | <img src="examples/30...Rff2.png" alt="黑车走到 f2，显示精彩走棋角标" width="480"> |

## 走棋标记

从 v0.2.0 升级时，删除 TOML 中的 `start`、`end` 和 `annotation`，合并为 `move = "e5f3:brilliant"`。命令行同样改用 `--move e5f3:brilliant`。

可选参数 `--move e2e4` 高亮起终点，`--move e2e4:brilliant` 额外显示终点角标。TOML 写作 `move = "e2e4:brilliant"`。每张图最多标记一步，支持 `tricky`、`forced` 等 12 种评注，详见[走棋标记](docs/annotations.md)。

走棋标记不会移动棋子。请用 FEN 指定需要展示的局面。支持 UCI 升变写法，如 `e7e8q`。

## 箭头

每条箭头可单独指定颜色，默认为 `yellow`，也支持 `red`、`blue` 和 `green`。

起终点相差 2 列 1 行或 1 列 2 行时，箭头默认先走 2 格，再直角转弯走 1 格。加上 `:mirror` 则先走 1 格，再转弯走 2 格。其他箭头会忽略这个标记。

例如，`g1f3` 默认经过 g3，`g1f3:mirror` 经过 f1。指定颜色时，把 `:mirror` 放在颜色后面。下面两种写法等效。

```sh
chessart --arrow g1f3:blue:mirror --arrow b1c3
```

```toml
arrows = ["g1f3:blue:mirror", "b1c3"]
```

## 参数

命令行优先于 TOML。指定任意 `--arrow` 后，命令行箭头会替换配置里的整个 `arrows` 列表。TOML 的多词键使用下划线，如 `top_left`、`dark_color`、`light_color`。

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
      --move <UCI[:ANNOTATION]>    Highlight one move, e.g. e2e4 or e2e4:brilliant
      --arrow <FROMTO[:COLOR][:mirror]>  Draw an arrow. Use :mirror for short leg first on knight moves. Repeat for multiple arrows
  -h, --help                       Print help
  -V, --version                    Print version
```
