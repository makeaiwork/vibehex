#!/bin/sh
# Redraws the README's pictures (docs/images/readme) from the fixture scenes,
# dark and light: src/rune_ui/tests/readme_media.rs draws them, ffmpeg encodes.
# Nothing on them comes from this Mac's settings, recordings or history.
#
#   scripts/readme-media.sh            # every picture
#   scripts/readme-media.sh sidebar    # the tests whose name matches
#
# quick-add keeps its first part, the Notes window, from the clip as it is.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
command -v ffmpeg >/dev/null || { echo "Needs ffmpeg." >&2; exit 1; }
work=$(mktemp -d "${TMPDIR:-/tmp}/readme-media.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM
mkdir "$work/support" "$work/media"

cd "$root"
HEX_NO_AUDIO=1 HEX_APPLICATION_SUPPORT_DIR="$work/support" \
  HEX_README_MEDIA="$work/media" HEX_README_NOTES="$root/docs/images/readme" \
  cargo test --locked --bin hex "rune_ui::tests::readme_media::${1:-}" -- --ignored
cp "$work"/media/* docs/images/readme/
ls "$work/media"
echo "Look at each one before you commit it."
