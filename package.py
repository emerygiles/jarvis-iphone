#!/usr/bin/env python3
"""Make Jarvis-setup.zip, the ready-made download: the built app, the setup scripts and the licences.  Run ./build.sh first."""
import json, os, re, subprocess, sys, zipfile
from pathlib import Path
R = Path(__file__).resolve().parent; D = R / "dev"
ENV = {**os.environ, "RUSTUP_HOME": str(D / "rustup"), "CARGO_HOME": str(D / "cargo"), "PATH": f"{D}/cargo/bin:{os.environ['PATH']}"}
def cargo(*a): return subprocess.run(["cargo", *a, "--manifest-path", D / "phonecore/Cargo.toml"], env=ENV, check=True, capture_output=True, text=True).stdout
used = {tuple(l.split()[:2]) for l in cargo("tree", "--target", "aarch64-apple-ios", "-e", "normal", "--prefix", "none").splitlines() if l.strip()}
notices = []
for p in sorted(json.loads(cargo("metadata", "--format-version", "1"))["packages"], key=lambda p: p["name"]):
    if (p["name"], "v" + p["version"]) not in used or p["name"] == "phonecore": continue
    home = Path(p["manifest_path"]).parent; home = home.parent if p["name"] == "idevice" else home
    texts = [f.read_text(errors="replace") for f in sorted(home.iterdir()) if f.is_file() and re.match("licen[sc]e|copying|copyright|notice", f.name, re.I)]
    if not texts:  # published without its licence file
        if p["name"] == "boringtun": texts = [(D / "licenses/boringtun.txt").read_text()]
        elif p["authors"] == ["Jackson Coxson"]: texts = ["Under the same MIT terms as idevice, by the same author."]
        else: sys.exit(f"No licence text for {p['name']} ({p['license']}).")
    notices.append(f"{p['name']} {p['version']} ({p['license']}) {p['repository'] or ''}\n{', '.join(p['authors'])}\n\n" + "\n\n".join(texts))
notices += [f"{n}\n\n{(D / f).read_text()}" for n, f in (("device-hub-ios", "device-hub-ios/LICENSE"), ("whisper.cpp and ggml", "whisper/src/LICENSE"))]
app = zipfile.ZipFile(R / "voice/HeyPhone.ipa")
if any(str(Path.home()).encode() in app.read(n) for n in app.namelist()): sys.exit("The app contains your home folder's name. Run ./build.sh again from a clean target folder.")
with zipfile.ZipFile(R / "Jarvis-setup.zip", "w", zipfile.ZIP_DEFLATED) as z:  # a fixed list, so that keys and pairings can never slip in
    for f in "setup.bat README.md LICENSE voice/HeyPhone.ipa voice/setup_phone.py voice/install.py voice/requirements.txt voice/ai.example.txt".split(): z.write(R / f, f"Jarvis/{f}")
    z.writestr("Jarvis/THIRD-PARTY.txt", ("\n\n" + "=" * 80 + "\n\n").join(notices))
print("made", R / "Jarvis-setup.zip", (R / "Jarvis-setup.zip").stat().st_size, "bytes,", len(notices), "licences")
