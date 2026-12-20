#!/bin/bash
# Record the gameplay edit with the original simulation, renderer and audio.
set -eo pipefail
cd "$(dirname "$0")"
mkdir -p build dist
python3 - <<'PY'
from pathlib import Path
s=Path("replay.c").read_text().replace("boot(world,0,0);","boot(world,0,0);size(960,540);hidden=1;")
s=s.replace('snd=fopen("snd.raw","wb");','snd=fopen("build/sequence.raw","wb");')
a=s.index('  if(show){')
b=s.index('  if(mode==WIN',a)
s=s[:a]+"""
  int n=48000/fps;
  I *a=audio(n,48000);
  const int shots[][2]={{0,1275},{1980,2544},{3861,4197},{8280,8790}};
  for(int j=0;j<N(shots);j++)if(i>=shots[j][0]&&i<shots[j][1]){
    int from=(i-shots[j][0])*n,to=(shots[j][1]-i)*n;
    for(int k=0;k<n;k++){
      float gain=ss(0,3600,from+k)*ss(0,j==2?31000:4900,to-k);
      a[k]*=gain;
    }
    fwrite(pixels(),4,W*H,out);fwrite(a,2,n,snd);
  }
"""+s[b:]
Path("build/film.c").write_text(s)
PY
clang -O3 -ffast-math -fwrapv -I. build/film.c -o build/film
build/film 1 60 3 0 2>build/film.log | ffmpeg -v error -y -f rawvideo -s 960x540 -pix_fmt rgba -r 60 -i - -vf 'scale=960:540:out_color_matrix=bt709,format=yuv420p' -c:v libx264 -crf 14 -threads 4 -preset fast -colorspace bt709 -color_primaries bt709 -color_trc bt709 -an build/sequence.mp4
# End in amber light after the last ride.
ffmpeg -v error -y -i build/sequence.mp4 -f s16le -ar 48000 -ac 1 -i build/sequence.raw -filter_complex '[0:v]split=3[v0][v1][v2];[1:a]asplit=3[a0][a1][a2];[v0]trim=end_frame=1839,setpts=PTS-STARTPTS[open];[v1]trim=start_frame=2175,setpts=PTS-STARTPTS[ride];[v2]trim=start_frame=1839:end_frame=2175,setpts=PTS-STARTPTS[end];[a0]atrim=end=30.65,asetpts=PTS-STARTPTS[aa];[a1]atrim=start=36.25,asetpts=PTS-STARTPTS[ab];[a2]atrim=start=30.65:end=36.25,asetpts=PTS-STARTPTS[ac];[open][aa][ride][ab][end][ac]concat=n=3:v=1:a=1[v][a]' -map '[v]' -map '[a]' -c:v libx264 -crf 14 -threads 4 -preset fast -colorspace bt709 -color_primaries bt709 -color_trc bt709 -pix_fmt yuv420p -c:a aac -b:a 160k -metadata title='Sandwake Ink' -movflags faststart dist/Ink.mp4
ffprobe -v error -show_entries stream=codec_name,width,height,r_frame_rate,duration,nb_frames -of compact dist/Ink.mp4
tail -1 build/film.log
