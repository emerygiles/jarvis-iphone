#!/usr/bin/env python3
"""Build HeyPhone.ipa on Linux: compile, work out which system library owns each symbol, link, package."""
import os, plistlib, re, subprocess, sys, zipfile
from pathlib import Path
V = Path(__file__).parent; DEV = V.parent / "dev"; B = V / "build"; B.mkdir(exist_ok=True)
LLD = DEV / "lld/usr/bin/ld64.lld"
ENV = {**os.environ, "LD_LIBRARY_PATH": ":".join(str(p) for p in (DEV / "lld").rglob("lib64"))}
subprocess.run([DEV / "zig/bin/python", "-m", "ziglang", "clang", "-target", "arm64-apple-ios15", "-ffreestanding", "-fblocks", "-fobjc-arc", "-O2", "-Wall",
                "-Wno-objc-root-class", "-c", V / "app.m", "-o", B / "app.o"], check=True)
def link(tbds):
    return subprocess.run([LLD, "-arch", "arm64", "-platform_version", "ios", "17.0", "17.0", "-dead_strip", "-S", "-no_adhoc_codesign", "--error-limit=0", "-o", B / "HeyPhone", B / "app.o", DEV / "phonecore/target/aarch64-apple-ios/release/libphonecore.a", DEV / "whisper/out-ios/libwhisper.a", *tbds], env=ENV, capture_output=True, text=True)
FW = lambda n: f"/System/Library/Frameworks/{n}.framework/{n}"
RULES = [(r"CLASS_\$_ML", FW("CoreML")), (r"^_AudioServices", FW("AudioToolbox")), (r"^__Z|^___gxx|^___cxa_(?!atexit)", "/usr/lib/libc++.1.dylib"), (r"CLASS_\$_(NSObject)$|^_{1,3}objc_", "/usr/lib/libobjc.A.dylib"), (r"CLASS_\$_SF", FW("Speech")), (r"CLASS_\$_AV", FW("AVFAudio")), (r"CLASS_\$_VN", FW("Vision")), (r"CLASS_\$_CA", FW("QuartzCore")),
         (r"CLASS_\$_UI|^_UI", FW("UIKit")), (r"CLASS_\$_NS|^_NS(?!Concrete)", FW("Foundation")), (r"^_CF|^___CF", FW("CoreFoundation")), (r".", "/usr/lib/libSystem.B.dylib")]
owners = {}
for s in sorted(set(re.findall(r"undefined symbol: (.+)", link([]).stderr))):
    s = re.sub(r"^OBJC_(META)?CLASS_\$_", lambda m: "_" + m[0], s.strip())
    owners.setdefault(next(lib for rule, lib in RULES if re.search(rule, s)), []).append(s)
tbds = []
for i, (lib, syms) in enumerate(owners.items()):
    t = B / f"{i}.tbd"; tbds.append(t)
    t.write_text(f"--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64-ios ]\ninstall-name: '{lib}'\nexports:\n  - targets: [ arm64-ios ]\n    symbols: [ {', '.join(chr(39) + s + chr(39) for s in syms)} ]\n...\n")
r = link(tbds)
if r.returncode: sys.exit(r.stderr[-3000:])
info = dict(CFBundleName="Hey Phone", CFBundleDisplayName="Hey Phone", CFBundleExecutable="HeyPhone", CFBundleIdentifier="com.heyphone", CFBundlePackageType="APPL", CFBundleVersion="1", CFBundleShortVersionString="1.0",
            CFBundleInfoDictionaryVersion="6.0", CFBundleSupportedPlatforms=["iPhoneOS"], MinimumOSVersion="17.0", LSRequiresIPhoneOS=True, UIDeviceFamily=[1], UILaunchScreen={}, UIBackgroundModes=["audio"],
            UISupportedInterfaceOrientations=["UIInterfaceOrientationPortrait"], NSMicrophoneUsageDescription="To hear your commands.", NSSpeechRecognitionUsageDescription="To understand your commands.", NSLocalNetworkUsageDescription="To reach your laptop.")
with zipfile.ZipFile(V / "HeyPhone.ipa", "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("Payload/HeyPhone.app/Info.plist", plistlib.dumps(info)); z.write(B / "HeyPhone", "Payload/HeyPhone.app/HeyPhone")
print("built", V / "HeyPhone.ipa", (V / "HeyPhone.ipa").stat().st_size, "bytes;", {k.split("/")[-1]: len(v) for k, v in owners.items()})
