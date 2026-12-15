# Changelog

本文件记录项目的重要变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)，版本遵循 [Semantic Versioning](https://semver.org/spec/v2.0.0.html)。

## Unreleased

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
