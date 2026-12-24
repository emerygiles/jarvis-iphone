#!/bin/bash
# Fetch every tool the build needs into dev/. Safe to run again. Needs: git curl unzip python3 (with venv), x86_64 Linux.
set -euo pipefail; cd "$(dirname "$0")"; . ./env.sh
for t in git curl unzip python3; do command -v $t >/dev/null || { echo "Please install $t first."; exit 1; }; done
echo "== Zig (C, C++ and Objective-C compiler)"
[ -x zig/bin/python ] || python3 -m venv zig
zig/bin/python -m pip install -q --disable-pip-version-check ziglang==0.17.1 uv
ln -sfn "$(zig/bin/python -I -c 'import ziglang; print(ziglang.__path__[0])')" ziglang
echo "== ld64.lld (Apple linker from LLVM)"
if [ ! -e lld/usr/bin/ld64.lld ]; then
  mkdir -p lld/usr/bin
  if L=$(command -v ld64.lld); then ln -s "$L" lld/usr/bin/ld64.lld
  elif command -v dnf >/dev/null; then (cd lld; dnf -q download --arch x86_64 lld lld-libs llvm-libs; for r in *.rpm; do rpm2cpio "$r" | cpio -idm --quiet; done)
  else echo "Install LLVM's lld (it must provide ld64.lld), then run this again."; exit 1; fi
fi
echo "== Python tools for talking to the phone"
export UV_PYTHON_INSTALL_DIR=$DEV/python
[ -x agent/bin/python ] || zig/bin/uv venv -q --python 3.12 agent  # the text reader does not support newer versions
zig/bin/uv pip install -q --python agent/bin/python pymobiledevice3==11.83.1 numpy==2.5.5 pillow==13.0.0 rapidocr_onnxruntime==1.4.4 qrcode==8.3.1 cryptography
echo "== Rust"
[ -x cargo/bin/rustup ] || curl -fsSL https://sh.rustup.rs | sh -s -- -y -q --no-modify-path --profile minimal --default-toolchain 1.100.1
rustup target add aarch64-apple-ios
echo "== idevice (speaks the phone's developer protocols)"
if [ ! -d device-hub-ios ]; then
  git clone -q https://github.com/JaviSoto/device-hub-ios; git -C device-hub-ios checkout -q 3779e12aa00c08bb34805fef8ffe375838cbe815
fi
if [ ! -e device-hub-ios/.jarvis ]; then
  python3 device-hub-ios/BuildSupport/bootstrap_idevice.py
  git -C device-hub-ios/Vendor/idevice apply "$DEV/patches/idevice.patch"; touch device-hub-ios/.jarvis
fi
if [ -e whisper/build.sh ]; then
  echo "== Whisper (speech to text)"; H=https://huggingface.co/ggerganov/whisper.cpp/resolve/main
  if [ ! -d whisper/src ]; then git clone -q https://github.com/ggml-org/whisper.cpp whisper/src; git -C whisper/src checkout -q c331e9ca30b539cb5104150cabd654b6d6cd011c; fi
  [ -e whisper/ggml-small.en-q5_1.bin ] || { curl -fL -o whisper/m.part $H/ggml-small.en-q5_1.bin; mv whisper/m.part whisper/ggml-small.en-q5_1.bin; }
  [ -d whisper/enc ] || { curl -fL -o whisper/enc.zip $H/ggml-small.en-encoder.mlmodelc.zip; unzip -q whisper/enc.zip -d whisper/enc.part; mv whisper/enc.part whisper/enc; rm whisper/enc.zip; }
fi
mkdir -p emptysdk; echo "Ready. Next: ./build.sh"
