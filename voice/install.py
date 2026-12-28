#!/usr/bin/env python3
"""Put the built Hey Phone app into LiveContainer over Wi-Fi and open it.  install.py --open only opens it, --copy only copies it."""
import asyncio, plistlib, sys, time, zipfile
from pathlib import Path
from pymobiledevice3.remote.core_device.app_service import AppServiceService
from pymobiledevice3.remote.core_device.hid_service import IndigoHIDService
from pymobiledevice3.remote.core_device.screen_capture_service import ScreenCaptureService
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel
from pymobiledevice3.services.house_arrest import HouseArrestService
from brain import Phone, key
HOST, APP = (Path(__file__).parent / ".livecontainer").read_text().strip(), "com.heyphone.app"

async def main():
    async with UserspaceRsdTunnel(remotepairing=True) as rsd, AppServiceService(rsd) as apps, IndigoHIDService(rsd) as hid, ScreenCaptureService(rsd) as cap:
        if "--open" not in sys.argv:
            async with await HouseArrestService.create(rsd, HOST, documents_only=True) as fs:
                d = f"/Documents/Applications/{APP}"
                if APP not in await fs.listdir("/Documents/Applications"): await fs.makedirs(d)
                with zipfile.ZipFile(Path(__file__).with_name("HeyPhone.ipa")) as z:
                    for n in z.namelist():
                        t, f, new = time.monotonic(), f"{d}/{n.split('/')[-1]}", z.read(n)
                        try: same = (await fs.stat(f))["st_size"] == len(new) and await fs.get_file_contents(f) == new
                        except Exception: same = False
                        if not same: await fs.set_file_contents(f, new)
                        print(n, "already there" if same else f"sent in {time.monotonic() - t:.1f}s", flush=True)
                if "LCAppInfo.plist" in await fs.listdir(d):  # make LiveContainer patch and sign the new binary, but keep the app's data folder
                    old = plistlib.loads(await fs.get_file_contents(f"{d}/LCAppInfo.plist"))
                    keep = {k: v for k, v in old.items() if not any(w in k.lower() for w in ("patch", "sign", "expir"))}
                    print("reset:", sorted(set(old) - set(keep))); await fs.set_file_contents(f"{d}/LCAppInfo.plist", plistlib.dumps(keep))
        if "--open" not in sys.argv:  # a fresh connection: listing a folder right after a write never answers
            async with await HouseArrestService.create(rsd, HOST, documents_only=True) as fs:
                ai = Path(__file__).parent / "ai.txt"  # the phone's own AI services
                root = "/Documents/Data/Application"
                for x in await fs.listdir(root) if ai.exists() else []:
                    try: await fs.stat(f"{root}/{x}/Documents/token.txt")
                    except Exception: continue
                    await fs.set_file_contents(f"{root}/{x}/Documents/ai.txt", ai.read_bytes()); print("AI settings copied")
                    m = Path(__file__).parent.parent / "dev/whisper/ggml-small.en-q5_1.bin"; there = f"{root}/{x}/Documents/{m.name}"  # the app downloads this itself when it is missing
                    try: have = (await fs.stat(there))["st_size"]
                    except Exception: have = 0
                    enc = m.parent / "enc/ggml-small.en-encoder.mlmodelc"  # the half that runs on the Neural Engine
                    for f in sorted(q for q in enc.rglob("*") if q.is_file()):
                        to = f"{root}/{x}/Documents/{f.relative_to(enc.parent)}"
                        try: same = (await fs.stat(to))["st_size"] == f.stat().st_size
                        except Exception: same = False
                        if not same: await fs.makedirs(to.rsplit("/", 1)[0]); await fs.set_file_contents(to, f.read_bytes()); print("copied", f.name, flush=True)
                    if have != m.stat().st_size: t = time.monotonic(); await fs.set_file_contents(there, m.read_bytes()); print(f"Whisper copied in {time.monotonic() - t:.0f}s", flush=True)
            print("installed")
        if "--copy" in sys.argv: return  # leaves the screen alone
        phone = Phone(hid, cap, apps)
        await apps.launch_application(HOST, kill_existing=True); await asyncio.sleep(3)
        async def row():
            phone.acted = time.monotonic()  # always a fresh picture
            return next((y for t, x, y in await phone.look().words if t.lower().replace(" ", "") == "heyphone" and .15 < y < .85), None)
        for _ in range(6):
            y = await row()
            if y and abs((await row() or 0) - y) < .004: await hid.tap(.8475, y + .012); break  # the list has stopped sliding
            if not y: await hid.drag(.5, .7, .5, .4, duration=.4); await asyncio.sleep(1)
        else: sys.exit("Hey Phone is not in LiveContainer's list")
        for _ in range(3):
            await asyncio.sleep(6); y = await row(); phone.acted = time.monotonic(); seen = [t for t, _, _ in await phone.look().words]
            if any("heyphone.." in key(t) or t.startswith("Say") for t in seen): break
            if y: await hid.tap(.8475, y + .012)  # the first press can be lost while LiveContainer signs the app
        print(seen)
asyncio.run(asyncio.wait_for(main(), 240))
