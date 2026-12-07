#!/bin/sh
# Installs Ekran from GitHub Releases on Linux or macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/muskec06/ekran/main/install.sh | sh
#
# EKRAN_VERSION      tag to install, e.g. v0.1.0 (default: the latest release;
#                    pre-releases only when named)
# EKRAN_INSTALL_DIR  where to put the binary (default: ~/.local/bin)
# EKRAN_BASE_URL     download base, for mirrors and tests
#                    (default: https://github.com/muskec06/ekran/releases)
#
# Downloads one archive and SHA256SUMS, checks the archive's checksum, and
# copies the binary. Touches nothing else.
set -eu

repo_url=${EKRAN_BASE_URL:-https://github.com/muskec06/ekran/releases}
version=${EKRAN_VERSION:-}
dir=${EKRAN_INSTALL_DIR:-$HOME/.local/bin}

say() { printf 'ekran install: %s\n' "$*" >&2; }
die() { say "$*"; exit 1; }

case "$(uname -s)" in
  Linux) os=unknown-linux-gnu ;;
  Darwin) os=apple-darwin ;;
  *) die "unsupported OS $(uname -s); on Windows use install.ps1" ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch=x86_64 ;;
  aarch64 | arm64) arch=aarch64 ;;
  *) die "unsupported CPU $(uname -m)" ;;
esac
target="$arch-$os"
archive="ekran-$target.tar.gz"

if [ -n "$version" ]; then
  base="$repo_url/download/$version"
else
  base="$repo_url/latest/download"
fi

if command -v curl > /dev/null 2>&1; then
  fetch() { curl -fsSL --retry 3 -o "$2" "$1"; }
elif command -v wget > /dev/null 2>&1; then
  fetch() { wget -q -O "$2" "$1"; }
else
  die "needs curl or wget"
fi
if command -v sha256sum > /dev/null 2>&1; then
  sha256() { sha256sum "$1" | cut -d ' ' -f 1; }
elif command -v shasum > /dev/null 2>&1; then
  sha256() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
  die "needs sha256sum or shasum to check the download"
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

say "downloading $archive (${version:-latest})"
fetch "$base/$archive" "$tmp/$archive" || die "download failed: $base/$archive"
fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS" || die "download failed: $base/SHA256SUMS"

expected=$(awk -v f="$archive" '$2 == f || $2 == "*" f { print $1 }' "$tmp/SHA256SUMS")
[ -n "$expected" ] || die "$archive is not listed in SHA256SUMS"
actual=$(sha256 "$tmp/$archive")
[ "$expected" = "$actual" ] || die "checksum mismatch for $archive (expected $expected, got $actual)"

tar xzf "$tmp/$archive" -C "$tmp"
mkdir -p "$dir"
cp "$tmp/ekran-$target/ekran" "$dir/ekran.new"
chmod 755 "$dir/ekran.new"
mv "$dir/ekran.new" "$dir/ekran"

say "installed $("$dir/ekran" --version) to $dir/ekran"
case ":$PATH:" in
  *":$dir:"*) ;;
  *) say "$dir is not on PATH; add it, e.g.: export PATH=\"$dir:\$PATH\"" ;;
esac
