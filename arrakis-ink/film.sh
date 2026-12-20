set -eo pipefail
clang -O3 -ffast-math -fwrapv pass.c -o pass
./pass 2>pass.log | ffmpeg -v error -y -f rawvideo -pix_fmt bgra -s:v 604x1240 -r 40 -i pipe:0 -c:v libx264 -threads 3 -preset veryfast -crf 16 -pix_fmt yuv420p -an pass.mp4
ffmpeg -v error -y -i pass.mp4 -f s16le -ar 48000 -ac 2 -i encounter.pcm -c:v copy -af 'afade=t=in:d=0.1,afade=t=out:st=29.44:d=0.53' -c:a aac -b:a 192k -shortest -movflags faststart Ink.mp4
ffmpeg -y -v error -i Ink.mp4 -vf 'fps=1/3.70,scale=218:-2,tile=4x2' -frames:v 1 notes.jpg
ffmpeg -y -v error -ss 23.67 -i Ink.mp4 -frames:v 1 sky.png

ffmpeg -v error -y -ss 19.38 -i Ink.mp4 -t 10.25 -c:v libx264 -pix_fmt yuv420p -threads 3 -preset fast -crf 15 -c:a aac -b:a 192k -af 'afade=t=in:d=0.1,afade=t=out:st=9.9:d=0.32' -movflags +faststart Rider.mp4
