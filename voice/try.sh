#!/bin/sh
# Drive the phone with the app's own core: try.sh "tap .5 .5" "shot /tmp/x.png"
V=$(cd "$(dirname "$0")/.." && pwd)
A=$($V/dev/agent/bin/python -c "
import asyncio
from pymobiledevice3.bonjour import browse_remotepairing
async def m():
    for a in await browse_remotepairing(timeout=4):
        for x in a.addresses:
            ip=getattr(x,'full_ip',None) or getattr(x,'ip',str(x))
            if ':' not in ip: print(ip,a.port); return
asyncio.run(m())" 2>/dev/null)
L=$V/voice/.phone-address  # used when the search finds nothing
if [ -n "$A" ]; then echo "$A" > "$L"; else A=$(cat "$L"); fi
exec $V/dev/phonecore/target/release/examples/try $A $V/voice/pairing.plist "$@"
