#!/usr/bin/env python3
"""Set up the phone from Linux or Windows: pair, install Hey Phone in LiveContainer, copy its settings, show the tunnel code.
  setup_phone.py                 everything; steps that are already done are skipped
  setup_phone.py --keep-tunnel   send a new app list or AI key without a new QR code
  setup_phone.py --find          only remember your LiveContainer's id"""
import asyncio, base64, json, os, plistlib, re, sys, uuid
from pathlib import Path
import qrcode
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PrivateKey
from pymobiledevice3.exceptions import AlreadyMountedError, DeviceNotFoundError
from pymobiledevice3.remote import tunnel_service as ts
from pymobiledevice3.remote.core_device.app_service import AppServiceService
from pymobiledevice3.remote.pair_setup import PairingDataComponentType as Part
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel
from pymobiledevice3.services.house_arrest import HouseArrestService
from pymobiledevice3.services.mobile_image_mounter import auto_mount
V = Path(__file__).parent; ROOT = "/Documents/Data/Application"
os.umask(0o077)  # these files hold keys

async def pair(show=lambda pin: print(f"\n  Enter this code on the phone: {pin}\n", flush=True), port=0):
    """One pairing for this computer and for the app. The library keeps its own record; the app also needs the phone's public key."""
    seen = {}; decode = ts.PairableHost.decode_tlv
    def spy(parts): d = decode(parts); seen.update(d if Part.INFO in d else {}); return d
    ts.PairableHost.decode_tlv = staticmethod(spy)
    try: done = await ts.serve_pairable_host(ts.PairableHostInfo("Hey Phone", identifier=str(uuid.uuid4()).upper()), port, show, timeout=600)
    finally: ts.PairableHost.decode_tlv = staticmethod(decode)
    r, p = plistlib.loads(done.record_path.read_bytes()), done.peer_device
    mine = dict(public_key=r["public_key"], private_key=r["private_key"], identifier=r["host_identifier"], alt_irk=r["host_alt_irk"])
    return plistlib.dumps(dict(mine=plistlib.dumps(mine), host=r["host_identifier"], account=p.account_id, model=p.model, name=p.name, udid=p.udid,
                               pairing_id=seen[Part.IDENTIFIER].decode(), irk=p.alt_irk, key=seen[Part.PUBLIC_KEY]), fmt=plistlib.FMT_BINARY)

async def main():
    find = "--find" in sys.argv
    if not find and not (V / "pairing.plist").exists():
        print('On the phone, on the same Wi-Fi: Settings > Developer > Paired Macs, then tap "Hey Phone".\nIf Windows asks about the firewall, allow Python on private networks.', flush=True)
        (V / "pairing.plist").write_bytes(await pair()); print("Paired.")
    print("Connecting to the phone over Wi-Fi. Keep it unlocked…", flush=True)
    async with UserspaceRsdTunnel(remotepairing=True) as rsd:
        try: await auto_mount(rsd); print("Developer image mounted.")
        except AlreadyMountedError: pass
    async with UserspaceRsdTunnel(remotepairing=True) as rsd:  # a new connection sees the image's services
        async with AppServiceService(rsd) as s: apps = [a for a in await s.list_apps() if a.get("name")]
        host = next((a["bundleIdentifier"] for a in apps if a["bundleIdentifier"].startswith("com.kdt.livecontainer")), None)
        if not host: sys.exit("LiveContainer is not on this phone. Install it first (see the README).")
        (V / ".livecontainer").write_text(host); print("LiveContainer:", host)
    if find: return
    import install  # reads the id saved above
    home = await app_home(host)
    if not home:
        async with UserspaceRsdTunnel(remotepairing=True) as rsd: await install.put_app(rsd)
        await asyncio.to_thread(input, "\nOn the phone: close LiveContainer fully, open it, run Hey Phone, allow the microphone and speech.\nThen press Enter here. ")
        home = await app_home(host)
        if not home: sys.exit("Hey Phone has not run yet. Open it in LiveContainer, then run this again.")
    names = {a["name"]: a["bundleIdentifier"] for a in apps if not a.get("isHidden") and "livecontainer" not in a["bundleIdentifier"].lower()}
    files = {"pairing.plist": (V / "pairing.plist").read_bytes(), "apps.json": json.dumps(names).encode()}
    if not (V / "ai.txt").exists() or "YOUR_OPENROUTER_KEY" in (V / "ai.txt").read_text(): print("No AI key in voice/ai.txt: only simple commands will work until you add one.")
    conf = None
    if "--keep-tunnel" not in sys.argv:
        app, wg = X25519PrivateKey.generate(), X25519PrivateKey.generate(); b64 = lambda b: base64.b64encode(b).decode()
        files["tunnel.txt"] = (app.private_bytes_raw() + wg.public_key().public_bytes_raw()).hex().encode()
        conf = f"[Interface]\nPrivateKey = {b64(wg.private_bytes_raw())}\nAddress = 10.7.1.1/32\n\n[Peer]\nPublicKey = {b64(app.public_key().public_bytes_raw())}\nAllowedIPs = 10.7.0.1/32\nEndpoint = 127.0.0.1:51820\n"
    async with UserspaceRsdTunnel(remotepairing=True) as rsd:
        await install.put_extras(rsd)  # AI settings and the speech model
        async with await HouseArrestService.create(rsd, host, documents_only=True) as fs:
            for n, b in files.items(): await fs.set_file_contents(f"{home}/{n}", b); print("copied", n)
    if conf:
        q = qrcode.QRCode(border=2); q.add_data(conf); q.print_ascii(invert=True)
        print('In the WireGuard app: + , "Create from QR code", scan this, name it HeyPhone, turn it on.\nThen close Hey Phone completely and open it again. The code holds a private key: do not share a picture of it.')

async def app_home(host):
    """Hey Phone's own folder inside LiveContainer, once it has run."""
    async with UserspaceRsdTunnel(remotepairing=True) as rsd, await HouseArrestService.create(rsd, host, documents_only=True) as fs:
        try: dirs = await fs.listdir(ROOT)
        except Exception: return None
        for d in dirs:
            try: token = (await fs.get_file_contents(f"{ROOT}/{d}/Documents/token.txt")).decode().strip()
            except Exception: continue
            if re.fullmatch("[0-9a-f]{32}", token): return f"{ROOT}/{d}/Documents"

if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"): sys.stdout.reconfigure(encoding="utf-8")  # Windows would refuse the QR code's blocks
    try: asyncio.run(main())
    except DeviceNotFoundError: sys.exit("The phone did not answer. Unlock it, keep it on the same Wi-Fi as this computer, and run this again.")
