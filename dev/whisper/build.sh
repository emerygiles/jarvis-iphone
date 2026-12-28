#!/bin/bash
# build.sh ios|host : compile whisper.cpp and shim.cpp into OUT/libwhisper.a
set -e; cd "$(dirname "$0")"; T=$1; O=$PWD/out-$T; mkdir -p $O; Z=$PWD/../ziglang; D=
if [ $T = ios ]; then A="-target aarch64-ios.17.0 -mcpu=apple_a17 -isystem $Z/lib/libc/include/any-darwin-any"; ARCH=arm; D="-DWHISPER_USE_COREML -DWHISPER_COREML_ALLOW_FALLBACK"; else A="-target x86_64-linux-gnu -march=native"; ARCH=x86; D=-D_GNU_SOURCE; fi
G=src/ggml; I="-I$G/include -I$G/src -I$G/src/ggml-cpu -Isrc/include -Isrc/src"; V='-DWHISPER_VERSION="x" -DGGML_VERSION="x" -DGGML_COMMIT="x" -DGGML_USE_CPU -DGGML_USE_CPU_REPACK -DNDEBUG'
printf '#pragma once\n#define GGML_VERSION "0"\n#define GGML_COMMIT "x"\n#define GGML_VERSION_MAJOR 1\n#define GGML_VERSION_MINOR 0\n#define GGML_VERSION_PATCH 0\n' > $G/src/ggml-version.h  # its own build makes this file
one() { f=$1; o=$O/$(echo $f | tr / _).o; [ $o -nt $f ] && return; case $f in *.c) C="cc -std=c11";; *) C="c++ -std=c++17";; esac; $Z/zig $C $A $D $V $I -O3 -fno-sanitize=all -w -c $f -o $o || { echo "FAILED $f"; return 1; }; }
export -f one; export O Z A D V I
ls $G/src/ggml.c $G/src/ggml.cpp $G/src/ggml-{alloc.c,backend.cpp,backend-dl.cpp,backend-meta.cpp,backend-reg.cpp,opt.cpp,quants.c,threading.cpp} $G/src/gguf.cpp $G/src/ggml-cpu/*.{c,cpp} $G/src/ggml-cpu/llamafile/*.cpp $G/src/ggml-cpu/amx/*.cpp $G/src/ggml-cpu/tiled/*.cpp $G/src/ggml-cpu/arch/$ARCH/*.{c,cpp} src/src/whisper.cpp shim.cpp 2>/dev/null | xargs -P 14 -I{} bash -c 'one {}'
rm -f $O/libwhisper.a; $Z/zig ar rcs $O/libwhisper.a $O/*.o; ls -la $O/libwhisper.a
