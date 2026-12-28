from pathlib import Path
import asyncio
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel
from pymobiledevice3.services.house_arrest import HouseArrestService
async def m():
    async with UserspaceRsdTunnel(remotepairing=True) as rsd:
        async with await HouseArrestService.create(rsd,(Path(__file__).parent / ".livecontainer").read_text().strip(),documents_only=True) as fs:
            r="/Documents/Data/Application"
            for x in await fs.listdir(r):
                try: await fs.stat(f"{r}/{x}/Documents/steps.txt")
                except Exception: continue
                print((await fs.get_file_contents(f"{r}/{x}/Documents/steps.txt")).decode())
asyncio.run(m())
