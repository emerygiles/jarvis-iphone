# Jarvis for iPhone

Say *"Jarvis, open TikTok"* or *"Jarvis, make this video 2x speed"* and your iPhone does it. The app hears its wake word, reads the screen, decides what to tap, and taps it, in any app.

- **Runs on the phone.** A computer is needed to build and set it up, not to use it.
- **No jailbreak and no Mac.** The app is built on Linux, without Apple's SDK, and runs inside [LiveContainer](https://github.com/LiveContainer/LiveContainer).
- **Asks before risky steps.** Sending, posting, buying, deleting and calling need a spoken yes. That check is in the code, not left to the AI.
- **Cheap.** Simple commands use no AI. In my use, a typical AI step cost about $0.0001 with Claude Haiku 5.5 through OpenRouter.

> **Work in progress.** I am releasing the working code in parts over several days. The [release plan](#release-plan) shows what comes when. The build works once parts 1 to 11 are out.

## How it works

```
 microphone ─► wake word (Apple's on-device recogniser) ─► Whisper small.en on the Neural Engine
                                                                    │ text
                       ┌────────────── simple command? ─────────────┤
                       ▼ no AI needed                               ▼
                 do it at once                   screen text + request ─► AI ─► JSON actions
                       │                                                            │
                       └──────────► taps, swipes, typing, app launches ◄────────────┘
                                                 │
                 the phone's own developer service, reached through a loopback tunnel
```

1. **Hearing.** Apple's recogniser only listens for "Jarvis" and shows live text. The final text comes from [whisper.cpp](https://github.com/ggml-org/whisper.cpp), with the heavy half on the Neural Engine (0.3 to 0.5 s on an iPhone 17 Pro Max).
2. **Seeing.** A screenshot is read with Apple's Vision framework. On/off switches and ticks are read from the pixels, because AI models get them wrong.
3. **Deciding.** The AI gets the screen as text and answers with a small list of actions. It gets the picture only when text is not enough.
4. **Acting.** iOS lets a paired computer take screenshots and send touches for developers. The app acts as that computer: WireGuard sends traffic for `10.7.0.1` to a small reflector inside the app, which returns it to the phone, so the phone connects to its own developer service.
5. **Long lists.** *"Add these people…"* reads a whole list by scrolling, asks the AI about 40 rows at a time, shows you the names, and ticks them only after your yes.

## What you need

| | |
|---|---|
| iPhone | iOS 27 is what I tested (17 Pro Max, 27.2.1). Other versions may need changes. Developer Mode on. |
| [LiveContainer](https://github.com/LiveContainer/LiveContainer) | Installed and signed the way its own guide describes. A free Apple ID signature must be renewed every 7 days. |
| [WireGuard](https://apps.apple.com/app/wireguard/id1441195209) | Free, from the App Store. Used only for the tunnel inside the phone. |
| Linux computer | x86_64, on the same Wi-Fi. Tested on Fedora 45. About 5 GB of free space. `git`, `curl`, `unzip`, `python3`, and LLVM's `lld` (fetched for you on Fedora). |
| An AI key | [OpenRouter](https://openrouter.ai) is what I use. Any HTTPS service with the usual chat-completions format works. Without a key only simple commands work. |

## Set it up

### 1. Build

```bash
git clone https://github.com/emerygiles/jarvis-iphone jarvis && cd jarvis
dev/setup.sh      # fetches the tools into dev/, nothing is installed on your system
./build.sh        # runs the tests, then makes voice/HeyPhone.ipa
```

The app is called **Hey Phone** on the phone; it answers to "Jarvis".

### 2. Let your computer talk to the phone

Turn on **Settings › Privacy & Security › Developer Mode**. Connect the phone with a cable once and accept *Trust*. Then:

```bash
export PATH=$PWD/dev/agent/bin:$PATH
pymobiledevice3 remote pair-host       # then pick this computer on the phone and enter the code
pymobiledevice3 mounter auto-mount     # the developer image; needed again after each phone restart
```

If a command has moved in your version, `pymobiledevice3 --help` lists the current names.

### 3. Pair the app itself

The app needs its own pairing record, so that the phone trusts it as a developer computer:

```bash
dev/phonecore/target/release/examples/pair voice/pairing.plist
```

On the phone, pick **Hey Phone** where nearby developer computers are offered for pairing (Settings, Developer) and enter the code printed in the terminal.

`voice/pairing.plist` **gives control of your phone. Never share or commit it.** It is in `.gitignore`.

### 4. Install

```bash
python voice/setup_phone.py --find     # remembers your LiveContainer's id
python voice/install.py --copy         # copies the app into LiveContainer
```

Close LiveContainer fully, open it again and run **Hey Phone** once. Allow the microphone and speech recognition.

### 5. Add your AI key

```bash
cp voice/ai.example.txt voice/ai.txt   # then put your key in it
```

One service per line: `URL MODEL KEY`. They are tried from top to bottom, so later lines are backups.

### 6. Connect the phone to itself

```bash
python voice/setup_phone.py
```

This copies the pairing, your app list and the AI settings to the app and prints a QR code. In WireGuard: **+ › Create from QR code**, name it `HeyPhone`, turn it on. Close Hey Phone fully and open it again. It should say *Say "Jarvis…"*.

Run `python voice/setup_phone.py --keep-tunnel` later to send a new app list or AI key without a new QR code.

## Use it

| Say | |
|---|---|
| "Jarvis, open Spotify" | no AI, starts while you are still talking |
| "Jarvis, scroll down", "next video", "go back" | no AI |
| "Jarvis, play lofi on YouTube" | no AI |
| "Jarvis, is dark mode on?" | checks and answers |
| "Jarvis, make this video 2x speed" | works in the open app |
| "Jarvis, when I say the bird app I mean X" | remembered on the phone |
| "Jarvis, forget everything" | deletes what it learned |
| "Jarvis, stop" | stops at once |

## Problems

| | |
|---|---|
| "I can't reach the phone's controls" | Turn on the HeyPhone tunnel in WireGuard. After a phone restart, mount the developer image again (step 2). |
| It does not hear you | It must show *Say "Jarvis…"*. Turn on Dictation in Settings › General › Keyboard so offline recognition is downloaded. |
| The app does not open | LiveContainer's signature may have run out. |
| It did something odd | `python voice/steps.py` prints every step of the last request: what it saw and what the AI answered. |

## Limits

- Speed is capped by the screenshots, 0.1 to 0.4 s each. iOS refuses a live video of the screen while the microphone is in use.
- It taps like a person does, so very long lists take minutes.
- WireGuard must be on, so another VPN cannot be on at the same time.
- A "yes" from someone nearby counts as yours while it is waiting for an answer.
- Automating an app may be against that app's rules. Check before you use it there.

## Privacy

Audio stays on the phone. The text on the screen, and sometimes a picture of it, goes to the AI service you choose. Requests to OpenRouter ask for providers that do not keep the data for training. What it learns about you stays in one file on the phone.

**Use it only on a phone that is yours.**

## Release plan

1. This guide
2. Build tools: Zig, LLVM's linker and Rust on Linux
3. Library patch for touches and links
4. Phone core: screenshots, taps, keys, app launch
5. Reading switches and ticks from pixels
6. Simple commands and the spoken yes
7. The AI loop
8. The tunnel inside the phone
9. The iOS app
10. Optional helper on the computer
11. Installing and first-run setup
12. Showing the steps of the last request
13. Whisper on the Neural Engine
14. Whisper in the app, and a switch for spoken replies
15. Long lists and remembered screens
16. "Jarvis" as the wake word
17. Learning from its user
18. Fixes and speed, as I find them

## Credits

- [skydive-ios](https://github.com/JuanQuenga/skydive-ios), the idea this started from
- [idevice](https://github.com/jkcoxson/idevice) by Jackson Coxson and [device-hub-ios](https://github.com/JaviSoto/device-hub-ios) by Javier Soto
- [pymobiledevice3](https://github.com/doronz88/pymobiledevice3), [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [boringtun](https://github.com/cloudflare/boringtun), [LiveContainer](https://github.com/LiveContainer/LiveContainer)

This project was built with [Claude Code](https://claude.com/claude-code), Anthropic's AI coding assistant, which wrote much of the code. The idea, the testing on a real phone and the decisions are mine.

## License

MIT. The projects above keep their own licenses.
