#!/usr/bin/env python3
"""Test the app: give it typed commands, lend it the AI, and time them.  drive.py [--no-ai] "open Settings" ...
Risky steps are never approved here."""
import asyncio, base64, json, sys, time
from brain import *

async def main():
    ai = "--no-ai" not in sys.argv
    async with UserspaceRsdTunnel(remotepairing=True) as rsd, AppServiceService(rsd) as apps:
        names = {a["name"]: a["bundleIdentifier"] for a in await apps.list_apps() if a.get("name") and not a.get("isHidden") and "livecontainer" not in a["bundleIdentifier"].lower()}
        mind = Mind(", ".join(f"{n}={b}" for n, b in sorted(names.items()))); await mind.start()
        c = await rsd.create_service_connection(PORT); c.reader._limit = 1 << 24
        def tell(m): c.writer.write((json.dumps(m) + "\n").encode())
        c.writer.write((await find_token(rsd) + "\n").encode()); tell({"apps": names}); await asyncio.sleep(3)
        tell({"test": ""})  # an earlier test may still be running
        for cmd in [a for a in sys.argv[1:] if a != "--no-ai"]:
            t = time.monotonic(); print("###", cmd); tell({"test": cmd})
            while True:
                m = json.loads(await asyncio.wait_for(c.reader.readline(), 60)); at = time.monotonic() - t
                if "think" in m:
                    raw = await mind.think(m["think"][0], base64.b64decode(m["think"][1])) if ai else ""
                    print(f"  {at:.2f}s picture arrived, {time.monotonic() - t:.2f}s AI answered: {raw[:170]!r}"); tell({"thought": raw})
                elif "log" in m and m["log"] != "Stopped.":
                    print(f"  {at:.2f}s phone finished: {m['log'][:200]!r}"); tell({"test": ""}); break  # "" cancels whatever is left, such as an unanswered question
            await asyncio.sleep(3)
        await mind.stop()
asyncio.run(asyncio.wait_for(main(), 170))
