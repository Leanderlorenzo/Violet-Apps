set -eo pipefail
clang -O3 -ffast-math -fwrapv replay.c -o tour
./tour film 1601 0 2> film.log | ffmpeg -y -v error -f rawvideo -pix_fmt bgra -s:v 648x1376 -r 40 -i pipe:0 -vcodec libx264 -preset veryfast -crf 16 -pix_fmt yuv420p -an run.mp4
ffmpeg -y -v error -i run.mp4 -f s16le -ar 48000 -ac 2 -i run.s16 -c:v copy -af 'afade=t=out:st=33.68:d=0.6' -c:a aac -b:a 192k -shortest -movflags +faststart "Ink.mp4"
tail -2 film.log
