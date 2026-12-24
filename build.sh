#!/bin/bash
# Test the core, then build voice/HeyPhone.ipa.   build.sh --install also copies it to the phone.
set -euo pipefail; cd "$(dirname "$0")"; . dev/env.sh
(cd dev/phonecore; cargo test -q --lib; cargo build -q --release --example pair --example try
 cargo rustc --release --target aarch64-apple-ios --lib --crate-type staticlib)
[ ! -e dev/whisper/build.sh ] || bash dev/whisper/build.sh ios
dev/agent/bin/python voice/build.py
[ "${1:-}" != --install ] || dev/agent/bin/python voice/install.py --copy
