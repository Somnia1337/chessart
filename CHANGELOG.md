# Changelog

本文件记录项目的重要变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)，版本遵循 [Semantic Versioning](https://semver.org/spec/v2.0.0.html)。

## Unreleased

## 0.4.0 - 2026-12-26

### Added

- 走棋评注新增 `tricky` 和 `forced`，支持命令行 `--move e2e4:tricky` 和 TOML `move = "e2e4:forced"`。
- 新增 `scripts/prepare-release.sh`，检查版本文档、格式、测试、Clippy 和发布构建，暂存发布文件并输出手动提交命令。新增文件路径通过参数传入，跳过 `examples/` 下的新文件。

## 0.3.0 - 2026-12-25

### Changed

- **不兼容变更**：CLI 和 TOML 使用单个 `move` 替代 `start`、`end` 和 `annotation`。例如，将 `--start e5 --end f3 --annotation brilliant` 改为 `--move e5f3:brilliant`，TOML 改为 `move = "e5f3:brilliant"`。旧参数和配置键不再接受。
- 迁移示例配置，更新 `20...Qf8` 的镜像箭头示意图。

### Added

- 支持只高亮走棋起终点，如 `--move e2e4`。可带 UCI 升变后缀，如 `e7e8q`。
- 马步箭头支持 `:mirror`，先走 1 格再转弯走 2 格。其他箭头忽略该后缀。
- 新增 [30...Rff2 示例](examples/30...Rff2.toml)，展示隐藏坐标的黑方视角裁剪。
- 新增系统测试，覆盖 CLI、TOML、图像渲染和错误处理，并补充 FEN 校验测试。

## 0.2.0 - 2026-12-15

### Added

- 命令行或 TOML 的 `output` 路径以 `.svg` 结尾时导出矢量棋盘，默认仍为 PNG。
- 支持用 `--arrow` 或 TOML 的 `arrows` 绘制多条彩色矢量箭头，马步自动转弯。

## 0.1.0 - 2026-12-11

### Added

- 支持从 FEN 生成正方形 PNG，可调整图片宽度、棋盘颜色、裁剪范围和黑白视角。
- 使用 SVG 棋子渲染。黑白兵与同一横排的其他棋子共用底线，棋盘坐标可开关。
- 支持 10 种走棋评注，可同时高亮起点和终点并在终点绘制 SVG 角标。
- 支持 TOML 配置和命令行覆盖，附默认棋盘和裁剪示例。
