# 走棋标记

省略 `move` 时不标记走棋。`--move e2e4` 用黄色高亮起终点。`--move e2e4:brilliant` 使用评注底色，并在终点绘制角标。TOML 写作 `move = "e2e4:brilliant"`。每步最多指定一个评注。支持 UCI 升变后缀，如 `e7e8q`。走棋标记只影响绘图，不校验走法合法性，也不改变 FEN 局面。裁剪时只绘制可见格上的底色和角标。

| 标记 | 棋盘底色 | 图标底色 |
| --- | --- | --- |
| `brilliant` | `#5CA797` | `#26C2A3` |
| `great` | `#8194A5` | `#749BBF` |
| `tricky` | `#8278BE` | `#7A66F4` |
| `forced` | `#90A48A` | `#96AF8B` |
| `best` | `#86A06A` | `#81B64C` |
| `excellent` | `#86A06A` | `#81B64C` |
| `good` | `#90A07F` | `#95B776` |
| `book` | `#B09782` | `#D5A47D` |
| `inaccuracy` | `#C1A85C` | `#F7C631` |
| `mistake` | `#C59770` | `#FFA459` |
| `miss` | `#C58078` | `#FF7769` |
| `blunder` | `#B2574D` | `#FA412D` |

Brilliant、Great 和 Blunder 的棋盘底色来自截图取样。Tricky 和 Forced 的棋盘底色沿用 unichess 的 `web/app.js`。其余底色用官方图标的主色与默认浅格 `#8A8987` 各取 50% 估算。同一步的两格使用同一底色。[Chess.com 分类说明](https://support.chess.com/en/articles/8572705-how-are-moves-classified-what-is-a-blunder-or-brilliant-etc) · [Book 图标来源](https://support.chess.com/en/articles/10328363-how-do-i-use-game-review-on-the-app)

终点角标使用 Chess.com 的原始 SVG，由本地渲染器按输出尺寸绘制。Tricky 和 Forced 的 SVG 复制自 unichess 的 `web/assets/annotations/`，源自 Chess.com Game Review 快照。其他素材取自公开镜像，图标版权归 Chess.com。角标宽度约为一格的 36%，常规位置向右越出 11.5%、向上越出 13%。终点位于图片右边缘或上边缘时，角标内切于终点格的右上角。[SVG 镜像及来源说明](https://github.com/T145/chess-mcp/blob/main/web/public/badges/README.md) · [角标比例与偏移参考](https://greasyfork.org/en/scripts/603910-chess-com-coach-icons-play-vs-computer/code)

棋盘坐标使用 Liberation Sans Bold 字形。浅格的文字为 `#667188`，深格为 `#282F3F`。
