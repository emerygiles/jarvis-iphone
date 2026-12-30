#!/usr/bin/env python3
"""Put the built Hey Phone app into LiveContainer over Wi-Fi and open it.  install.py --open only opens it, --copy only copies it."""
import asyncio, io, plistlib, sys, time, urllib.request, zipfile
from pathlib import Path
from pymobiledevice3.remote.core_device.app_service import AppServiceService
from pymobiledevice3.remote.core_device.hid_service import IndigoHIDService
from pymobiledevice3.remote.core_device.screen_capture_service import ScreenCaptureService
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel
from pymobiledevice3.services.house_arrest import HouseArrestService
HOST, APP = (Path(__file__).parent / ".livecontainer").read_text().strip(), "com.heyphone.app"
W = Path(__file__).parent.parent / "dev/whisper"

async def put_app(rsd):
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

async def put_extras(rsd):
    """AI settings and the speech model, for a Hey Phone that has run once."""
    enc = W / "enc/ggml-small.en-encoder.mlmodelc"  # the half of Whisper that runs on the Neural Engine
    if not enc.exists():
        print("Fetching the speech model (about 160 MB)…", flush=True)
        data = await asyncio.to_thread(lambda: urllib.request.urlopen("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.en-encoder.mlmodelc.zip").read())
        zipfile.ZipFile(io.BytesIO(data)).extractall(enc.parent)
    async with await HouseArrestService.create(rsd, HOST, documents_only=True) as fs:
        root = "/Documents/Data/Application"
        for x in await fs.listdir(root):
            try: await fs.stat(f"{root}/{x}/Documents/token.txt")
            except Exception: continue
            ai = Path(__file__).parent / "ai.txt"
            lines = [l for l in ai.read_text().splitlines() if l.strip() and "YOUR_" not in l] if ai.exists() else []  # skip example lines that were not filled in
            if lines: await fs.set_file_contents(f"{root}/{x}/Documents/ai.txt", "\n".join(lines).encode()); print("AI settings copied")
            for f in sorted(q for q in enc.rglob("*") if q.is_file()):
                to = f"{root}/{x}/Documents/{f.relative_to(enc.parent).as_posix()}"
                try: same = (await fs.stat(to))["st_size"] == f.stat().st_size
                except Exception: same = False
                if not same: await fs.makedirs(to.rsplit("/", 1)[0]); await fs.set_file_contents(to, f.read_bytes()); print("copied", f.name, flush=True)
            m = W / "ggml-small.en-q5_1.bin"; there = f"{root}/{x}/Documents/{m.name}"  # the app downloads this itself when it is missing
            if not m.exists(): continue
            try: have = (await fs.stat(there))["st_size"]
            except Exception: have = 0
            if have != m.stat().st_size: t = time.monotonic(); await fs.set_file_contents(there, m.read_bytes()); print(f"Whisper copied in {time.monotonic() - t:.0f}s", flush=True)

async def main():
    if "--open" not in sys.argv:
        async with UserspaceRsdTunnel(remotepairing=True) as rsd: await put_app(rsd)
        async with UserspaceRsdTunnel(remotepairing=True) as rsd: await put_extras(rsd)  # a fresh connection: listing a folder right after a write never answers
        print("installed")
    if "--copy" in sys.argv: return  # leaves the screen alone
    from brain import Phone, key  # only needed to press the button; its text reader is a big download
    async with UserspaceRsdTunnel(remotepairing=True) as rsd, AppServiceService(rsd) as apps, IndigoHIDService(rsd) as hid, ScreenCaptureService(rsd) as cap:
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
if __name__ == "__main__": asyncio.run(asyncio.wait_for(main(), 600))
