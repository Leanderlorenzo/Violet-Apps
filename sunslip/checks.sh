set -e
clang -O1 -fwrapv -ffast-math -fsanitize=address,undefined -fno-sanitize-recover=all sim.c -o safe
./safe test
clang -O1 -fwrapv -ffast-math -fsanitize=address,undefined -fno-sanitize-recover=all inputs.c -o inputs
./inputs
node verify.mjs
