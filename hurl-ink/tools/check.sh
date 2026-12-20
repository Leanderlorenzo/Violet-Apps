#!/bin/bash
# Use the same simulation, renderer and touch handling as the released game.
set -euo pipefail
cd "$(dirname "$0")/.."
rustc="${RUSTC:-/Applications/Violet Agent.app/Contents/Resources/toolchain/bin/rustc}"
mkdir -p target dist
build() { "$rustc" --edition=2021 -O "$@"; }
build --test apps/hurlink/src/main.rs -o target/inktests
target/inktests
build tools/playthrough.rs -o target/run
for form in pistol creature;do
    for mode in touch keys;do
        echo "$form $mode"
        target/run --"$form" --"$mode" 2>"target/$form-$mode.log"
        grep completed "target/$form-$mode.log"
    done
done
build tools/walls.rs -o target/walls
target/walls 2>target/travel.log
test "$(grep -c Stone target/travel.log)" = 5
test "$(grep -c Land target/travel.log)" = 3
echo 'Verified five wall contacts and three landings.'
if [[ "${1:-}" = "--video" ]]; then
    build tools/look.rs -o target/look
    target/look 3 800 3 0 0 | ffmpeg -y -loglevel error -f rawvideo -s 1080x2400 -pix_fmt bgra -i - -frames:v 1 dist/Dead-Air.png
    (target/run --pistol --touch --video 2>target/reel.log && target/walls render 2>target/wall-reel.log) |
        ffmpeg -y -loglevel error -f rawvideo -s 1080x2400 -pix_fmt bgra -r 60 -i - -c:v libx264 -crf 16 -threads 4 -preset veryfast -pix_fmt yuv420p target/cut.mp4
    cat target/Hurl.pcm target/ride.pcm >target/reel.pcm
    fade=$(awk -v n="$(wc -c <target/reel.pcm)" 'BEGIN { print n/192000-0.14 }')
    ffmpeg -y -loglevel error -i target/cut.mp4 -f s16le -ar 48000 -ac 2 -i target/reel.pcm -c:v copy -c:a aac -b:a 192k -af "afade=t=out:st=$fade:d=0.14" -movflags +faststart dist/Dead-Air.mp4
    ffprobe -v error -show_entries stream=width,height,nb_frames,duration,r_frame_rate -of compact dist/Dead-Air.mp4
fi
