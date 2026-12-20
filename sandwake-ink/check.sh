#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p build
python3 build.py web
node verify.mjs
clang -O3 -ffast-math -fwrapv daylight.c -o build/daylight
./build/daylight
clang -O2 -fwrapv -fsanitize=address,undefined -fno-omit-frame-pointer fontcheck.c -o build/fontcheck
./build/fontcheck
clang -O2 -fwrapv -fsanitize=address,undefined -fno-omit-frame-pointer tests.c -o build/tests
./build/tests
clang -O3 -ffast-math -fwrapv visibility.c -o build/visibility
./build/visibility
clang -O3 -ffast-math -fwrapv framing.c -o build/framing
./build/framing
clang -O3 -ffast-math -fwrapv replay.c -o build/replay
for seed in 0 811 625 439 253 67 405 885; do
    ./build/replay 0 30 0 "$seed" 2>"build/route-$seed.txt"
    tail -1 "build/route-$seed.txt"
done

# A mobile mount carries the rider without any input until landing.
for seed in 0 811 625 439 253 67 405 885; do
    ./build/replay 0 30 3 "$seed" 2>"build/mobile-$seed.txt"
    grep 'WON 1 .* RIDES [1-9] THROWS 0 ' "build/mobile-$seed.txt"
done

# No catch inputs at all. Lures still work as diversions.
for seed in 0 811 625 439 253 67 405 885; do
    ./build/replay 0 30 2 "$seed" 2>"build/foot-$seed.txt"
    grep 'WON 1 .* RIDES 0 ' "build/foot-$seed.txt"
done
