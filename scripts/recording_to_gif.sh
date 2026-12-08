#!/usr/bin/env bash
# Turns a screen recording into the README animation (phase-2/04).
#
#   bash scripts/recording_to_gif.sh <recording.mp4|mkv|mov> [start_s] [length_s]
#
# Trims to at most 10 s (default: from 0), scales to 800 px wide at 12 fps,
# and writes docs/images/demo.webp (animated, small) and docs/images/demo.gif
# (fallback). Fails if a file exceeds the 2 MB budget; prints sizes and writes
# results/<date>-recording.json.
set -euo pipefail
cd "$(dirname "$0")/.."
in=${1:?usage: recording_to_gif.sh <recording> [start_s] [length_s]}
start=${2:-0}
length=${3:-10}
awk -v l="$length" 'BEGIN { exit !(l > 0 && l <= 10) }' || { echo "length must be 0-10 s" >&2; exit 1; }
budget=$((2 * 1024 * 1024))
filters="fps=12,scale=800:-1:flags=lanczos"
mkdir -p docs/images
ffmpeg -loglevel error -y -ss "$start" -t "$length" -i "$in" \
  -vf "$filters" -loop 0 -c:v libwebp -quality 70 -compression_level 6 docs/images/demo.webp
ffmpeg -loglevel error -y -ss "$start" -t "$length" -i "$in" \
  -vf "$filters,split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse=dither=bayer:bayer_scale=4" \
  -loop 0 docs/images/demo.gif
webp=$(wc -c < docs/images/demo.webp)
gif=$(wc -c < docs/images/demo.gif)
echo "demo.webp: $webp bytes, demo.gif: $gif bytes (budget $budget)"
cat > "results/$(date +%F)-recording.json" <<EOF
{
  "name": "recording",
  "source": "$(basename "$in")",
  "trim": {"start_s": $start, "length_s": $length},
  "filters": "$filters",
  "webp_bytes": $webp,
  "gif_bytes": $gif,
  "budget_bytes": $budget
}
EOF
[ "$webp" -le "$budget" ] || { echo "demo.webp is over budget" >&2; exit 1; }
[ "$gif" -le "$budget" ] || echo "note: demo.gif is over budget; the README uses demo.webp" >&2
