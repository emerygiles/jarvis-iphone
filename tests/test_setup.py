"""Pairs setup_phone.py with a pretend phone over a real socket, and checks the record the app will read.  Runs on Linux and Windows."""
import asyncio, base64, json, os, plistlib, struct, sys, tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent.parent / "voice"))
import setup_phone as s
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305
from cryptography.hazmat.primitives.kdf.hkdf import HKDF
from opack2 import dumps
from pymobiledevice3.remote.srp import SrpClient
ts, P = s.ts, s.Part
decode = ts.PairableHost.decode_tlv  # before setup_phone.py listens in on it
T, B = ts.PairingDataComponentTLV8, ts.PairingDataComponentTLVBuf
who = Ed25519PrivateKey.generate(); PHONE = "PHONE-PAIRING-ID"

async def phone(port, pin):
    r, w = await asyncio.open_connection("127.0.0.1", port)
    def send(v): w.write(ts.RPPairingPacket(body=json.dumps({"message": {"plain": {"_0": v}}, "originatedBy": "host", "sequenceNumber": 0}).encode()).build())
    async def recv():
        await r.readexactly(len(ts.REPAIRING_PACKET_MAGIC)); return json.loads(await r.readexactly(struct.unpack(">H", await r.readexactly(2))[0]))["message"]["plain"]["_0"]
    def tlv(*parts): send({"event": {"_0": {"pairingData": {"_0": {"data": base64.b64encode(B.build([T(k, v[i:i + 255]) for k, v in parts for i in range(0, len(v), 255)])).decode()}}}}})
    async def back(): return decode(B.parse(base64.b64decode((await recv())["event"]["_0"]["pairingData"]["_0"]["data"])))
    send({"request": {"_0": {"handshake": {"_0": {"hostOptions": {"attemptPairVerify": False}}}}}}); await recv()
    tlv((P.STATE, b"\x01")); m2 = await back()
    c = SrpClient(await pin); c.process(m2[P.PUBLIC_KEY], m2[P.SALT])
    tlv((P.STATE, b"\x03"), (P.PUBLIC_KEY, c.public), (P.PROOF, c.proof)); assert c.verify_server_proof((await back())[P.PROOF])
    key = HKDF(algorithm=hashes.SHA512(), length=32, salt=b"Pair-Setup-Encrypt-Salt", info=b"Pair-Setup-Encrypt-Info").derive(c.key)
    info = dumps({"altIRK": b"i" * 16, "accountID": "ACCOUNT", "model": "iPhone19,1", "name": "Test", "remotepairing_udid": "0000-TEST"})
    me = B.build([T(P.IDENTIFIER, PHONE.encode()), T(P.PUBLIC_KEY, who.public_key().public_bytes_raw()), T(P.SIGNATURE, b"s" * 64), T(P.INFO, info)])
    tlv((P.STATE, b"\x05"), (P.ENCRYPTED_DATA, ChaCha20Poly1305(key).encrypt(b"\0\0\0\0PS-Msg05", me, b""))); m6 = await back()
    host = decode(B.parse(ChaCha20Poly1305(key).decrypt(b"\0\0\0\0PS-Msg06", m6[P.ENCRYPTED_DATA], b""))); w.close(); return host

async def main():
    pin = asyncio.get_running_loop().create_future(); port = 47321
    job = asyncio.create_task(s.pair(pin.set_result, port))
    for _ in range(50):
        await asyncio.sleep(.2)
        try: host = await phone(port, pin); break
        except ConnectionRefusedError: pass
    d = plistlib.loads(await job); mine = plistlib.loads(d["mine"])
    assert d["key"] == who.public_key().public_bytes_raw() and d["pairing_id"] == PHONE and d["irk"] == b"i" * 16
    assert (d["account"], d["model"], d["name"], d["udid"]) == ("ACCOUNT", "iPhone19,1", "Test", "0000-TEST")
    assert mine["public_key"] == host[P.PUBLIC_KEY] and mine["identifier"] == d["host"] == host[P.IDENTIFIER].decode()
    assert Ed25519PrivateKey.from_private_bytes(mine["private_key"]).public_key().public_bytes_raw() == mine["public_key"]
    print("pairing record: ok")
    if len(sys.argv) > 1: Path(sys.argv[1]).write_bytes(plistlib.dumps(d, fmt=plistlib.FMT_BINARY))

with tempfile.TemporaryDirectory() as t:  # never touch this computer's real pairing records
    ts.create_pairing_records_cache_folder = lambda *a: Path(t)
    asyncio.run(asyncio.wait_for(main(), 60))
