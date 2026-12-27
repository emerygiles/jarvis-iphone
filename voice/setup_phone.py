#!/usr/bin/env python3
"""First-run setup, once per phone, after the app was opened once in LiveContainer.
Finds LiveContainer, makes the tunnel keys, and copies the pairing, app list and AI settings into the app's own folder."""
import asyncio, base64, json, os, re, sys
from pathlib import Path
import qrcode
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PrivateKey
from pymobiledevice3.remote.core_device.app_service import AppServiceService
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel
from pymobiledevice3.services.house_arrest import HouseArrestService
V = Path(__file__).parent; ROOT = "/Documents/Data/Application"
os.umask(0o077)  # these files hold keys

async def main():
    async with UserspaceRsdTunnel(remotepairing=True) as rsd:
        async with AppServiceService(rsd) as s: apps = [a for a in await s.list_apps() if a.get("name")]
        host = next((a["bundleIdentifier"] for a in apps if a["bundleIdentifier"].startswith("com.kdt.livecontainer")), None)
        if not host: sys.exit("LiveContainer is not on this phone.")
        (V / ".livecontainer").write_text(host); print("LiveContainer:", host)
        if "--find" in sys.argv: return
        if not (V / "pairing.plist").exists(): sys.exit("No voice/pairing.plist yet: run dev/phonecore/target/release/examples/pair voice/pairing.plist")
        async with await HouseArrestService.create(rsd, host, documents_only=True) as fs:
            home = None
            for d in await fs.listdir(ROOT):
                try: token = (await fs.get_file_contents(f"{ROOT}/{d}/Documents/token.txt")).decode().strip()
                except Exception: continue
                if re.fullmatch("[0-9a-f]{32}", token): home = f"{ROOT}/{d}/Documents"
            if not home: sys.exit("Open Hey Phone in LiveContainer once, then run this again.")
            names = {a["name"]: a["bundleIdentifier"] for a in apps if not a.get("isHidden") and "livecontainer" not in a["bundleIdentifier"].lower()}
            files = {"pairing.plist": (V / "pairing.plist").read_bytes(), "apps.json": json.dumps(names).encode()}
            if (V / "ai.txt").exists(): files["ai.txt"] = (V / "ai.txt").read_bytes()
            else: print("No voice/ai.txt: only simple commands will work until you add one (see the README).")
            conf = None
            if "--keep-tunnel" not in sys.argv:
                app, wg = X25519PrivateKey.generate(), X25519PrivateKey.generate(); b64 = lambda b: base64.b64encode(b).decode()
                files["tunnel.txt"] = (app.private_bytes_raw() + wg.public_key().public_bytes_raw()).hex().encode()
                conf = f"[Interface]\nPrivateKey = {b64(wg.private_bytes_raw())}\nAddress = 10.7.1.1/32\n\n[Peer]\nPublicKey = {b64(app.public_key().public_bytes_raw())}\nAllowedIPs = 10.7.0.1/32\nEndpoint = 127.0.0.1:51820\n"
            for n, b in files.items(): await fs.set_file_contents(f"{home}/{n}", b); print("copied", n)
    if conf:
        q = qrcode.QRCode(border=2); q.add_data(conf); q.print_ascii(invert=True)
        print('In the WireGuard app: + , "Create from QR code", scan this, name it HeyPhone, turn it on.\nThen close Hey Phone completely and open it again. The code holds a private key: do not share a picture of it.')
asyncio.run(asyncio.wait_for(main(), 180))
