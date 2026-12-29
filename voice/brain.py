#!/usr/bin/env python3
"""Hey Phone's brain: takes spoken commands from the phone app, looks at the screen, acts, answers.
usage: brain.py            serve the phone app
       brain.py "command"  run one typed command (for testing)"""
import asyncio, base64, io, json, os, re, sys, time
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageStat
from pymobiledevice3.remote.core_device.app_service import AppServiceService
from pymobiledevice3.remote.core_device.hid_service import IndigoHIDService
from pymobiledevice3.remote.core_device.screen_capture_service import ScreenCaptureService
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel
from pymobiledevice3.services.house_arrest import HouseArrestService
from rapidocr_onnxruntime import RapidOCR

HOST_APP, PORT, MAX_STEPS = (Path(__file__).parent / ".livecontainer").read_text().strip(), 8766, 25
# Tapping any of these needs a spoken yes. Checked here in code, whatever the model decides.
RISKY = re.compile(r"^\W*(send|pay|buy|purchase|order|place order|check ?out|delete|erase|remove|post|publish|call|facetime|transfer|subscribe|unsubscribe|"
                   r"confirm|block|report|unfollow|unfriend|sign out|log ?out|reset|uninstall|offload|submit|donate|bid|agree|accept|follow|install|get|shut ?down|power off|restart|transfer or reset)\b", re.I)
YES = re.compile(r"\W*((yes|yeah|yep|sure|ok|okay|please|do it|go ahead|confirm|send it)\W*)+", re.I)  # the whole reply must mean yes
PROMPT = (Path(__file__).parent / "prompt.txt").read_text() + "Installed apps: "


def log(*a): print(time.strftime("%H:%M:%S"), *a, flush=True)


class Mind:
    """One warm Claude session, so each decision takes about a second."""
    def __init__(self, apps): self.system, self.p, self.turns = PROMPT + apps, None, 0

    async def start(self):
        await self.stop()
        self.p = await asyncio.create_subprocess_exec(
            "claude", "-p", "--model", "haiku", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--tools", "", "--strict-mcp-config",
            "--setting-sources", "", "--no-session-persistence", "--system-prompt", self.system, stdin=-1, stdout=-1, stderr=-3, limit=1 << 24, cwd="/")
        self.turns = 0

    async def stop(self):
        if self.p and self.p.returncode is None: self.p.kill(); await self.p.wait()
        self.p = None

    async def think(self, text, jpg):
        if not self.p or self.p.returncode is not None: await self.start()
        self.turns += 1
        content = [{"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": base64.b64encode(jpg).decode()}}, {"type": "text", "text": text}]
        self.p.stdin.write((json.dumps({"type": "user", "message": {"role": "user", "content": content}}) + "\n").encode())
        await self.p.stdin.drain()
        while line := await self.p.stdout.readline():
            m = json.loads(line)
            if m.get("type") == "result":
                if m.get("is_error"): raise RuntimeError(str(m.get("result"))[:200])
                return m["result"]
        raise RuntimeError("the AI session ended")


class Look:
    """One picture of the screen. The AI gets the picture at once; the text is read beside it."""
    def __init__(self, phone): self.phone, self.t, self.pic = phone, time.monotonic(), asyncio.create_task(phone.shot()); self.words = asyncio.create_task(self.read())

    async def read(self):
        """[(text, x, y)] with positions from 0 to 1."""
        im = await self.pic
        found, _ = await asyncio.to_thread(self.phone.ocr, np.array(im)[:, :, ::-1])
        return [(t, sum(p[0] for p in box) / 4 / im.width, sum(p[1] for p in box) / 4 / im.height) for box, t, score in found or [] if float(score) > .6]

    async def jpg(self):
        im, out = await self.pic, io.BytesIO(); im.resize((500, round(im.height * 500 / im.width))).save(out, "JPEG", quality=70); return out.getvalue()

    async def moved(self, other):
        a, b = [(await x.pic).resize((66, 143)) for x in (self, other)]
        return max(ImageStat.Stat(ImageChops.difference(a, b)).mean)

    async def find(self, target):
        """(x, y, texts at that spot). Raises ValueError when the text is missing or appears more than once."""
        words = await self.words
        if isinstance(target, (int, float, str)):
            k = key(str(target)); hits = [w for w in words if key(w[0]) == k] or [w for w in words if len(k) > 3 and k in key(w[0])]
            if not k or len(hits) != 1: raise ValueError(f"{len(hits)} places on screen read {target!r}; use [x,y]")
            return hits[0][1], hits[0][2], [hits[0][0]]
        x, y = (min(max(float(v), 0), 1) for v in target)
        return x, y, [t for t, a, b in words if abs(a - x) < .12 and abs(b - y) < .025]


class Phone:
    def __init__(self, hid, cap, apps):
        self.hid, self.cap, self.apps, self.ocr = hid, cap, apps, RapidOCR(intra_op_num_threads=8, use_cls=False)
        self.lock, self.ahead, self.acted = asyncio.Lock(), None, 0

    async def shot(self):
        async def grab():
            async with self.lock: return (await self.cap.capture_screenshot())["image"]
        def shrink(png): im = Image.open(io.BytesIO(png)).convert("RGB"); return im.resize((660, round(im.height * 660 / im.width)))
        return await asyncio.to_thread(shrink, await asyncio.shield(grab()))  # "stop" must not cut a reply in half

    def look_ahead(self):
        """Start looking now, so the screen is ready when the user finishes talking."""
        if not self.ahead or self.ahead.t < max(self.acted, time.monotonic() - 1): self.ahead = Look(self)

    def look(self):
        """The current screen; reuses a look already under way if nothing has been done since."""
        ahead, self.ahead = self.ahead, None
        return ahead if ahead and ahead.t >= max(self.acted, time.monotonic() - 2.5) else Look(self)

    async def key(self, usage, shift=False):
        if shift: await self.hid.send_button(7, 0xE1, 1)
        await self.hid.send_button(7, usage, 1); await asyncio.sleep(.012); await self.hid.send_button(7, usage, 2)
        if shift: await self.hid.send_button(7, 0xE1, 2)
        await asyncio.sleep(.012)

    async def type(self, text):
        from pymobiledevice3.remote.core_device.hid_service import ASCII_TO_HID
        for ch in text.translate({0x2019: "'", 0x2018: "'", 0x201C: '"', 0x201D: '"', 0x2014: "-"}):
            if ch in ASCII_TO_HID: await self.key(*ASCII_TO_HID[ch])

    async def act(self, a, at=None):
        if "open" in a:
            if "livecontainer" in a["open"].lower(): raise ValueError("LiveContainer hosts this assistant and must stay open")
            await self.apps.launch_application(a["open"], kill_existing=False)
        elif "tap" in a: await self.hid.tap(*at[:2])
        elif "type" in a: await self.type(str(a["type"]))
        elif "key" in a: await self.key({"enter": 0x28, "backspace": 0x2A}[a["key"]])
        elif "home" in a: await self.hid.send_button(12, 0x40, 1); await asyncio.sleep(.05); await self.hid.send_button(12, 0x40, 2)
        elif "back" in a: await self.hid.drag(.002, .5, .72, .5, steps=12, duration=.15, edge=2)
        elif "swipe" in a:
            x1, y1, x2, y2 = {"up": (.5, .58, .5, .18), "down": (.5, .2, .5, .6), "left": (.85, .5, .15, .5), "right": (.15, .5, .85, .5)}[a["swipe"]]
            await self.hid.drag(x1, y1, x2, y2, duration=.25)
        elif "wait" in a: await asyncio.sleep(min(float(a["wait"]), 5))
        else: raise ValueError(f"unknown action {a}")
        self.acted = time.monotonic()


def key(s): return re.sub(r"[^a-z0-9]", "", s.lower())


def app_in(text, names):
    """'open Spotify and play jazz' -> (Spotify's bundle id, True because more follows)."""
    m = re.match(r"(?:please |can you |could you )?(?:open|launch|start|go to|pull up)(?: up)?(?: the| my)? (.+)", text.strip(), re.I)
    if not m: return None, False
    for part, more in [(m[1], False)] + [(m[1][:j.start()], True) for j in re.finditer(r",? (?:and|then)\b", m[1], re.I)]:
        part = re.sub(r"( app)?( please)?[.!?]?$", "", part, flags=re.I)
        if b := names.get(key(part)): return b, more
    return None, False


class Talk:
    """Handles the user's words as they arrive. Simple commands never wait for the AI."""
    def __init__(self, phone, names, tell): self.phone, self.names, self.tell, self.opened, self.launch = phone, {key(n): b for n, b in names.items()}, tell, None, None

    async def partial(self, text):
        b, _ = app_in(text, self.names)
        if b and b != self.opened:
            self.opened, self.launch = b, asyncio.create_task(self.phone.act({"open": b})); await self.launch; log("opened early")
        self.phone.look_ahead()

    async def quick(self, text):
        """Do a simple command. Returns None when finished, or the request to hand to the AI."""
        early, self.opened = self.opened, None
        if self.launch: await asyncio.gather(self.launch, return_exceptions=True); early = None if self.launch.exception() else early; self.launch = None
        b, more = app_in(text, self.names); low = text.lower().strip(" .!?")
        if b:
            if b != early: await self.phone.act({"open": b})
            if more: return f"{text}\n({b} is already open.)"
        elif re.fullmatch(r"(go |go to |take me )?(the )?home( screen)?", low): await self.phone.act({"home": 1})
        elif m := re.fullmatch(r"(?:scroll|swipe) (up|down|left|right)", low):
            flip = {"up": "down", "down": "up"} if low.startswith("scroll") else {}
            await self.phone.act({"swipe": flip.get(m[1], m[1])})
        elif m := re.fullmatch(r"(?:tap|press|click|hit)(?: on)?(?: the)? (.+?)(?: button)?", low):
            try: at = await self.phone.look().find(m[1])
            except ValueError: return text
            if danger({"tap": m[1]}, at, False): return text
            await self.phone.act({"tap": m[1]}, at)
        else: return text
        await self.tell({"status": "Done", "done": 1})


def danger(a, at, typed, searching=False):
    """Why this action needs a spoken yes, or "". Decided here, not by the AI alone."""
    if a.get("risky"): return str(a["risky"])
    if "tap" in a:
        if hit := next((t for t in at[2] if RISKY.search(t)), None): return f"tap {hit}"
        if not at[2] and (typed or RISKY.search(str(a.get("icon", "")))): return f"tap {a.get('icon') or 'an unlabeled button'}"  # often a Send arrow
    if a.get("key") == "enter" and typed and not searching: return "press Enter, which may send it"
    return ""


async def carry_out(command, phone, mind, tell, answer):
    """Run one spoken command. tell(dict) talks to the user; answer() waits for their next words."""
    async def ask(q): await tell({"say": q, "ask": 1}); return await answer()
    note, begin, typed, retried, searching = f"User says: {command}", time.monotonic(), False, False, False
    for step in range(MAX_STEPS):
        t = time.monotonic(); look = phone.look(); jpg = await look.jpg(); seen = time.monotonic(); later = Look(phone)
        raw = await mind.think(note, jpg); thought = time.monotonic()
        try: plan = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
        except ValueError: note = "That was not one JSON object. Try again."; continue
        log(f"step {step}: picture {seen - t:.2f}s, AI {thought - seen:.2f}s, total so far {thought - begin:.1f}s", json.dumps(plan)[:260])
        moved = await look.moved(later)
        if moved > 12 and not retried: note, retried = "The screen was still loading, so nothing was done. Here it is now.", True; continue
        if moved > 1.5: look = later
        note, retried = "Done. Here is the screen now.", False
        for i, a in enumerate(plan.get("do") or []):
            try:
                async def locate(): return await look.find(a["tap"]) if "tap" in a else None
                if "tap" in a and i and phone.acted > look.t: await asyncio.sleep(.3); look = Look(phone)  # an earlier action changed the screen
                at = await locate()
                if at: searching = any(t.strip().lower().startswith("search") for t in at[2])  # Enter in a search box sends nothing
                if risk := danger(a, at, typed, searching):
                    reply = await ask(f"I'm about to {risk}. Should I?")
                    if not YES.fullmatch(reply): note = f"The user did not approve that. They said: {reply}"; break
                    look = Look(phone); at = await locate()  # they may have moved the screen while answering
                    if at and at[2] and not a.get("risky") and danger(a, at, typed, searching) not in ("", risk): note = "The screen changed. Look again."; break
                await phone.act(a, at); typed = typed or "type" in a
            except (ValueError, KeyError, IndexError, TypeError) as e: note = f"Action {a} failed: {e}"; break
            except Exception as e: note = f"Action {a} failed: {type(e).__name__} {e}"[:300]; break
        else:
            if plan.get("ask"): note = f"The user answered: {await ask(plan['ask'])}"; continue
            if plan.get("done"): await tell({"say": plan.get("say") or "Done.", "done": 1}); return
        if plan.get("do"): await asyncio.sleep(.35)  # let the new screen draw: cheaper than asking the AI about a half-drawn one
        if plan.get("say") and not plan.get("done"): await tell({"status": plan["say"]})
    await tell({"say": "That took too many steps, so I stopped.", "done": 1})


async def find_token(rsd):
    async with await HouseArrestService.create(rsd, HOST_APP, documents_only=True) as fs:
        root = "/Documents/Data/Application"
        for d in await fs.listdir(root):
            try: t = (await fs.get_file_contents(f"{root}/{d}/Documents/token.txt")).decode().strip()
            except Exception: continue
            if re.fullmatch("[0-9a-f]{32}", t): return t
    raise RuntimeError("open Hey Phone once so it can create its key")


async def session(typed=None):
    async with UserspaceRsdTunnel(remotepairing=True) as rsd:
        while not typed:  # with the app closed, a knock every 5 s costs almost nothing; everything below does not
            try:
                c = await rsd.create_service_connection(PORT)
                try: await asyncio.wait_for(c.reader.read(1), .7)  # a closed app hangs up at once; an open one waits for our key
                except asyncio.TimeoutError: break
                finally: c.writer.close()
            except ConnectionResetError: pass
            await asyncio.sleep(5)
        await serve(rsd, typed)


async def serve(rsd, typed):
    async with IndigoHIDService(rsd) as hid, ScreenCaptureService(rsd) as cap, AppServiceService(rsd) as apps:
        names = {}
        for a in await apps.list_apps():
            b, n = a.get("bundleIdentifier"), a.get("name")
            if b and n and not a.get("isHidden") and "livecontainer" not in b.lower(): names[n] = b
        phone, mind = Phone(hid, cap, apps), Mind(", ".join(f"{n}={b}" for n, b in sorted(names.items())))
        await mind.start(); log("phone ready,", len(names), "apps")
        try:
            if typed:
                async def tell(m): log("TELLS USER:", m)
                async def answer(): return "no"  # typed tests never approve risky steps
                talk, said = Talk(phone, names, tell), typed.split()  # arrives word by word, like speech
                for i in range(len(said)): asyncio.create_task(talk.partial(" ".join(said[:i + 1]))); await asyncio.sleep(.3)
                log("STOPPED TALKING"); await asyncio.sleep(.7); t = time.time()
                if rest := await talk.quick(typed): await asyncio.wait_for(carry_out(rest, phone, mind, tell, answer), 80)
                return log(f"finished {time.time() - t:.2f}s after the command arrived")
            conn = await rsd.create_service_connection(PORT)
            r, w = conn.reader, conn.writer
            async def tell(m): w.write((json.dumps(m) + "\n").encode()); await w.drain()
            w.write((await find_token(rsd) + "\n").encode()); await w.drain(); log("voice app connected")
            conn.reader._limit = 1 << 24  # pictures arrive as one long line
            await tell({"apps": names})
            words, job, waiting, talk = asyncio.Queue(), None, False, Talk(phone, names, tell)
            async def answer():
                nonlocal waiting
                waiting = True
                try: return await asyncio.wait_for(words.get(), 45)
                except asyncio.TimeoutError: return "no answer"
                finally: waiting = False
            async def run(cmd):
                try:
                    t = time.time()
                    if rest := await talk.quick(cmd): await carry_out(rest, phone, mind, tell, answer)
                    log(f"finished {time.time() - t:.2f}s after the command arrived")
                    if mind.turns > 15: await mind.start()
                except asyncio.CancelledError: await mind.start(); raise
                except Exception as e: log("ERROR", type(e).__name__, e); await tell({"say": "Something went wrong, so I stopped.", "done": 1})
            async def ahead(text):
                try: await talk.partial(text)
                except Exception as e: talk.opened = None; log("early step failed:", type(e).__name__, e)
            while line := await r.readline():
                m = json.loads(line)
                if "stop" in m or (waiting and m.get("heard", "").lower() in ("stop", "cancel")):
                    if job and not job.done(): job.cancel(); await asyncio.gather(job, return_exceptions=True)
                    await tell({"say": "Stopped.", "done": 1})
                elif "think" in m:  # the phone runs itself and only borrows the AI
                    async def think(note, jpg):
                        t = time.monotonic()
                        try: raw = await mind.think(note, base64.b64decode(jpg))
                        except Exception as e: raw = ""; log("AI failed:", type(e).__name__, e)
                        log("asked:", note.split("\n")[0][:160]); log(f"AI for the phone {time.monotonic() - t:.2f}s", raw[:200]); await tell({"thought": raw})
                    thinking = asyncio.create_task(think(*m["think"]))
                elif "log" in m: log("phone:", m["log"][:200])
                elif "partial" in m:
                    if not job or job.done(): early = asyncio.create_task(ahead(m["partial"]))
                elif m.get("heard"):
                    if job and not job.done(): (words.put_nowait(m["heard"]) if waiting else None)
                    else: log("COMMAND"); job = asyncio.create_task(run(m["heard"]))
            if job: job.cancel()
            raise ConnectionError("voice app closed")
        finally: await mind.stop()


async def main():
    if sys.argv[1:]: return await session(" ".join(sys.argv[1:]))
    while True:
        try: await session()
        except Exception as e: log("waiting:", type(e).__name__, str(e)[:160])
        await asyncio.sleep(4)

if __name__ == "__main__": asyncio.run(main())
