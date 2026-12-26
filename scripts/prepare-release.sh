#!/bin/sh
# Pass new release files explicitly. Existing examples may change, new ones stay local.
set -eu
cd "$(dirname "$0")/.."

if ! git diff --cached --quiet --diff-filter=A -- examples; then
    echo "New examples already staged. Unstage them before preparing a release." >&2
    exit 1
fi

cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
version=$(cargo run --quiet --locked --release -- --version)
version=${version#chessart }
grep -Fq "## $version - " CHANGELOG.md
grep -Fq "[v$version 更新记录]" README.md

git diff --check
git add -u -- Cargo.toml Cargo.lock CHANGELOG.md README.md src assets docs tests examples
git add -- scripts/prepare-release.sh "$@" ':(exclude)examples/**'
git diff --cached --check
git diff --cached --stat
printf '\ngit commit -m "release: v%s"\n' "$version"
