//! Turns the user's words into actions. Simple commands never need the AI; risky ones need a spoken yes.
use crate::lists::{self, Map}; use crate::user;
use regex_lite::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, atomic::{AtomicBool, Ordering::SeqCst}};
use std::time::Duration;

pub type Word = (String, f64, f64); // text and its centre, 0..1 from the top left
pub trait Host: Sync {
    fn act(&self, command: &str) -> Result<(), String>; // "tap .5 .5", "open BUNDLE", "shot"
    fn words(&self, picture: &str) -> Result<Vec<Word>, String>;
    /// Picture plus note to the AI; its reply. Err when no AI is reachable.
    fn think(&self, picture: &str, note: &str) -> Result<String, String>;
    /// Which of these rows fit, by position. Judged in small parts, since an AI given hundreds at once starts to pick them all.
    fn choose(&self, _want: &str, _rows: &[String]) -> Result<Vec<usize>, String> { Err("no AI".into()) }
    fn tell(&self, message: Value);
    fn answer(&self) -> String;
    /// What is kept between runs: map.json (known screens) and user.json (what it learned about the user).
    fn load(&self, _: &str) -> String { String::new() }
    fn save(&self, _: &str, _: &str) {}
    fn pause(&self, s: f64) { std::thread::sleep(Duration::from_secs_f64(s)) }
}
pub static STOP: AtomicBool = AtomicBool::new(false);
static OPENED: Mutex<Option<String>> = Mutex::new(None);

macro_rules! re { ($n:ident, $r:expr) => { static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); } }
// Tapping any of these needs a spoken yes. Checked here in code, whatever the AI decides.
re!(RISKY, r"(?i)^\W*(send|pay|buy|purchase|order|place order|check ?out|delete|erase|remove|post|publish|call|facetime|transfer|subscribe|unsubscribe|confirm|block|report|unfollow|unfriend|sign out|log ?out|reset|uninstall|offload|submit|donate|bid|agree|accept|follow|install|get|shut ?down|power off|restart|transfer or reset)\b");
re!(YES, r"(?i)^\W*((yes|yeah|yep|sure|ok|okay|please|do it|go ahead|confirm|send it)\W*)+$"); // the whole reply must mean yes
re!(OPEN, r"(?i)^(?:please |can you |could you )?(?:open|launch|start|go to|pull up)(?: up)?(?: the| my)? (.+)$");
re!(JOIN, r"(?i),? (?:and|then)\b");
re!(TAIL, r"(?i)( app)?( please)?[.!?]?$");
re!(HOME, r"^(go |go to |take me )?(the )?home( screen)?$");
re!(BACK, r"^(go |take me )?back$");
re!(YOUTUBE, r"(?i)^(?:please |can you |could you )?(?:(?:play|watch|put on|find|look up|search(?: for)?) (.+?) (?:on|in) youtube|search youtube for (.+?))(?: please)?[.!?]?$");
re!(PLAY, r"(?i)^(?:please |can you |could you )?(?:play|watch|put on)\b");
re!(VIEWS, r"(?i)\d[\d.,]*\s?[KMB]? views\b|\d\s?[a-z]\S{0,5} ag"); // "18M 13y ago", read loosely
re!(SCROLL, r"^(?:please |can you |could you |now )?(scroll|swipe|flick)(?: (?:the|this|to the|my))?(?: (?:screen|page|videos?|tiktoks?|reels?|shorts?))?(?: (up|down|left|right))?(?: (?:the|on|through|in|a)\b.{0,24})?(?: (once|twice|\d+ times|one time|two times|three times|four times|five times))?(?: please)?$");
re!(NEXT, r"^(?:please |can you |could you |now )?(?:(?:go |swipe |scroll |skip )?(?:to )?(?:the )?(next|previous|last)(?: (?:video|tiktok|reel|short|one|post))?|(skip)(?: (?:this|it|the))?(?: (?:video|tiktok|reel|short|one))?)(?: please)?$");
re!(TAP, r"^(?:tap|press|click|hit)(?: on)?(?: the)? (.+?)(?: button)?$");

pub fn key(s: &str) -> String { s.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect() }

/// "open Spotify and play jazz" -> (Spotify's bundle id, true because more follows).
pub fn app_in(text: &str, apps: &HashMap<String, String>) -> Option<(String, bool)> {
    let said = OPEN.captures(text.trim())?.get(1)?.as_str();
    let parts = std::iter::once((said, false)).chain(JOIN.find_iter(said).map(|j| (&said[..j.start()], true)));
    for (part, more) in parts { if let Some(b) = apps.get(&key(&TAIL.replace(part, ""))) { return Some((b.clone(), more)); } }
    None
}

/// Where to tap, and the texts at that spot.
pub fn find(target: &Value, words: &[Word]) -> Result<(f64, f64, Vec<String>), String> {
    if let Some(p) = target.as_array() {
        let (Some(x), Some(y)) = (p.first().and_then(Value::as_f64), p.get(1).and_then(Value::as_f64)) else { return Err("tap needs [x,y]".into()) };
        let (x, y) = (x.clamp(0., 1.), y.clamp(0., 1.));
        return Ok((x, y, words.iter().filter(|w| (w.1 - x).abs() < 0.12 && (w.2 - y).abs() < 0.025).map(|w| w.0.clone()).collect()));
    }
    let name = target.as_str().map(str::to_owned).unwrap_or_else(|| target.to_string());
    let k = key(&name);
    let mut hits: Vec<_> = words.iter().filter(|w| key(&w.0) == k).collect();
    if hits.is_empty() && k.len() > 3 { hits = words.iter().filter(|w| key(&w.0).contains(&k)).collect(); }
    if hits.iter().any(|w| w.2 >= 0.12) { hits.retain(|w| w.2 >= 0.12); } // the same words in the title or search box above are not the thing to tap
    if hits.len() > 1 && k.len() > 3 && hits.iter().all(|w| key(&w.0) == k) { hits.sort_by(|a, b| a.2.total_cmp(&b.2)); hits.truncate(1); } // the same label twice: take the top one
    match hits.as_slice() { [w] if !k.is_empty() => Ok((w.1, w.2, vec![w.0.clone()])), [] => Err(format!("nothing on screen reads {name:?}")),
        many => Err(format!("{} places on screen read {name:?}; tap one of {}", many.len(), many.iter().map(|w| format!("[{:.3},{:.3}]", w.1, w.2)).collect::<Vec<_>>().join(" "))) }
}

/// True when a text both pictures share has moved, so a tap could miss.
pub fn sliding(a: &[Word], b: &[Word]) -> bool {
    a.iter().any(|w| { let mut m = b.iter().filter(|v| v.0 == w.0); match (m.next(), m.next()) { (Some(v), None) => (v.1 - w.1).abs() > 0.008 || (v.2 - w.2).abs() > 0.004, _ => false } })
}
/// True when most texts are still exactly where they were. Bars at the top and bottom stay put on every page, hence "most".
pub fn stayed(a: &[Word], b: &[Word]) -> bool {
    let a: Vec<_> = a.iter().filter(|w| w.2 > 0.055).collect();
    let still = a.iter().filter(|w| b.iter().any(|v| v.0 == w.0 && (v.1 - w.1).abs() < 0.02 && (v.2 - w.2).abs() < 0.008)).count();
    !a.is_empty() && still * 10 >= a.len() * 7
}
/// Full-page videos only turn on a quick flick; a finger that stops first makes them spring back.
fn flick(h: &dyn Host, up: bool) -> Result<(), String> { h.act(if up { "drag .5 .72 .5 .26 .12" } else { "drag .5 .3 .5 .76 .12" }) }
/// Scroll a list exactly. If nothing moved, flick instead.
fn scroll(h: &dyn Host, up: bool) -> Result<(), String> {
    let look = || -> Result<Vec<Word>, String> { h.act("shot 1")?; h.words("1") };
    let before = look()?;
    h.act(if up { "scroll .5 .58 .5 .18 .25" } else { "scroll .5 .2 .5 .6 .25" })?; h.pause(0.3);
    if stayed(&before, &look()?) { flick(h, up)?; h.pause(0.3); }
    Ok(())
}
/// Read the screen until it stops moving.
pub fn settle(h: &dyn Host, mut words: Vec<Word>) -> Result<Vec<Word>, String> {
    for _ in 0..6 {
        if STOP.load(SeqCst) { break; }
        h.act("shot 1")?;
        let next = h.words("1")?;
        let moving = sliding(&words, &next); words = next;
        if !moving { break; }
    }
    Ok(words)
}

/// Why this action needs a spoken yes, or "".
pub fn danger(a: &Value, at: Option<&(f64, f64, Vec<String>)>, typed: bool) -> String {
    match &a["risky"] { Value::Null | Value::Bool(false) => {} Value::String(s) if s.is_empty() => {} Value::String(s) => return s.clone(), _ => return "do something that can't be undone".into() }
    if let Some((_, _, near)) = at {
        if let Some(t) = near.iter().find(|t| RISKY.is_match(t)) { return format!("tap {t}"); }
        let icon = a["icon"].as_str().unwrap_or("");
        if near.is_empty() && (typed || RISKY.is_match(icon)) { return format!("tap {}", if icon.is_empty() { "an unlabeled button" } else { icon }); } // often a Send arrow
    }
    if a["key"] == "enter" && typed { return "press Enter, which may send it".into(); }
    String::new()
}

pub fn usage(c: char) -> Option<(u32, bool)> {
    Some(match c {
        'a'..='z' => (c as u32 - 97 + 4, false), 'A'..='Z' => (c as u32 - 65 + 4, true), '1'..='9' => (c as u32 - 49 + 0x1E, false), '0' => (0x27, false),
        '\n' => (0x28, false), ' ' => (0x2C, false),
        _ => {
            const PLAIN: &str = "-=[]\\;'`,./"; const SHIFT: &str = "_+{}|:\"~<>?"; const AT: [u32; 11] = [0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38];
            if let Some(i) = PLAIN.find(c) { (AT[i], false) } else if let Some(i) = SHIFT.find(c) { (AT[i], true) } else { ("!@#$%^&*()".find(c)? as u32 + 0x1E, true) }
        }
    })
}

/// Results for some words, without hunting for a search box. The link is built here, so the AI can send words but never choose an address.
fn search(h: &dyn Host, words: &str, youtube: bool) -> Result<(), String> {
    let q: String = words.bytes().map(|b| match b { b' ' => "+".into(), b if b.is_ascii_alphanumeric() => (b as char).to_string(), b => format!("%{b:02X}") }).collect();
    let link = if youtube { format!("youtube.com/results?search_query={q}&sp=EgIQAQ%3D%3D") } else { format!("google.com/search?q={q}") };
    for _ in 0..if youtube { 2 } else { 1 } {
        h.act(&format!("url https://www.{link}"))?;
        if !youtube { break; }
        h.pause(0.8); // the page from before is still showing
        let (mut last, mut tapped) = (-1.0, false);
        for _ in 0..8 { // Safari offers the YouTube app at the top; without the app, its web page will do
            if STOP.load(SeqCst) { return Ok(()); }
            h.pause(0.2); h.act("shot 1")?;
            let words = h.words("1")?;
            let safari = words.iter().any(|w| w.2 > 0.88 && w.0.to_lowercase().contains("youtube.com"));
            if tapped { if !safari { return Ok(()); } break; } // still in Safari: the tap missed, so start over
            if let Some(w) = words.iter().find(|w| w.0.eq_ignore_ascii_case("open") && w.1 > 0.7 && w.2 < 0.14) {
                if (w.2 - last).abs() > 0.003 { last = w.2; continue; } // still moving
                h.act(&format!("tap {:.4} {:.4}", w.1, w.2))?; tapped = true; h.pause(1.0);
            }
        }
        if !tapped { break; }
    }
    Ok(())
}

pub fn act(h: &dyn Host, a: &Value, at: Option<&(f64, f64, Vec<String>)>) -> Result<(), String> {
    if let Some(b) = a["open"].as_str() {
        if b.to_lowercase().contains("livecontainer") { return Err("LiveContainer hosts this assistant and must stay open".into()); }
        return h.act(&format!("open {b}"));
    }
    if let [x, y] = a["hold"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect::<Vec<_>>()[..] { // press and hold: a drag that goes nowhere
        if ![x, y].iter().all(|v| (0.0..=1.0).contains(v)) { return Err("hold needs a place from 0 to 1".into()); }
        return h.act(&format!("drag {x} {y} {x} {y} 0.9"));
    }
    if let Some((x, y, _)) = at { return h.act(&format!("tap {x:.4} {y:.4}")); }
    if let Some(t) = a["type"].as_str() {
        for c in t.chars() {
            if STOP.load(SeqCst) { return Ok(()); }
            let c = match c { '\u{2018}' | '\u{2019}' => '\'', '\u{201C}' | '\u{201D}' => '"', '\u{2014}' | '\u{2013}' => '-', c => c };
            if c == '\n' { return Err("typing a new line could send the message; use the enter key".into()); }
            let (u, s) = usage(c).ok_or(format!("cannot type {c:?}"))?;
            h.act(&format!("key {u} {}", s as u8))?;
        }
        return Ok(());
    }
    if let Some(t) = a["search"].as_str() { return search(h, t, a["on"] == "youtube"); }
    match a["key"].as_str() { Some("enter") => return h.act("key 40 0"), Some("backspace") => return h.act("key 42 0"), _ => {} }
    if !a["home"].is_null() { return h.act("home"); }
    if !a["back"].is_null() { // some pages ignore the swipe: then press the arrow, unless a word is there instead
        let look = || -> Result<Vec<Word>, String> { h.act("shot 1")?; h.words("1") };
        let texts = |w: &[Word]| w.iter().filter(|w| w.2 > 0.05).map(|w| w.0.clone()).collect::<Vec<_>>(); // the clock may change
        let before = look()?;
        h.act("back")?; h.pause(0.6);
        let after = look()?;
        if texts(&before) == texts(&after) && !after.iter().any(|w| w.1 < 0.2 && (0.06..0.115).contains(&w.2)) { return h.act("tap 0.078 0.087"); }
        return Ok(());
    }
    match a["swipe"].as_str() {
        Some("up") => return scroll(h, true), Some("down") => return scroll(h, false),
        Some("left") => return h.act("drag .85 .5 .15 .5 .25"), Some("right") => return h.act("drag .15 .5 .85 .5 .25"), _ => {}
    }
    if let Some(s) = a["wait"].as_f64() { h.pause(s.clamp(0., 5.)); return Ok(()); }
    Err(format!("unknown action {a}"))
}

/// The user is still talking: open an app as soon as its name is clear.
pub fn partial(h: &dyn Host, text: &str, apps: &HashMap<String, String>) {
    let Some((b, _)) = app_in(text, apps) else { return };
    let mut o = OPENED.lock().unwrap();
    if o.as_deref() != Some(&b) { *o = act(h, &json!({"open": b}), None).is_ok().then_some(b); }
}

/// True for commands that need no AI, so they can start before the user's pause is over.
pub fn simple(text: &str, apps: &HashMap<String, String>) -> bool {
    let low = text.trim().trim_matches(|c| " .!?".contains(c)).to_lowercase();
    app_in(text, apps).is_some_and(|a| !a.1) || [&*HOME, &*BACK, &*SCROLL, &*NEXT].iter().any(|r| r.is_match(&low))
}

/// Do a simple command. Some(request) is what is left for the AI.
fn quick(h: &dyn Host, text: &str, apps: &HashMap<String, String>) -> Result<Option<String>, String> {
    let early = OPENED.lock().unwrap().take();
    let low = text.trim().trim_matches(|c| " .!?".contains(c)).to_lowercase();
    if let Some((b, more)) = app_in(text, apps) {
        if early.as_deref() != Some(&b) { act(h, &json!({"open": b}), None)?; }
        if more { h.pause(0.5); return Ok(Some(format!("{text}\n({b} is already open.)"))); }
    } else if let Some(m) = YOUTUBE.captures(text.trim()) {
        let what = m.get(1).or(m.get(2)).map_or("", |m| m.as_str());
        search(h, what, true)?;
        if PLAY.is_match(text.trim()) { // the first video: the line under it says how old it is
            for n in 0..5 {
                if STOP.load(SeqCst) { return Ok(None); }
                h.act("shot 1")?; let words = settle(h, h.words("1")?)?;
                if let Some(w) = words.iter().find(|w| w.2 > 0.15 && w.2 < 0.85 && VIEWS.is_match(&w.0)) { h.act(&format!("tap 0.3 {:.4}", w.2))?; h.tell(json!({"status": format!("Playing {what}")})); return Ok(None); }
                if n > 0 { act(h, &json!({"swipe": "up"}), None)?; } // a large advert can fill the first screen
                h.pause(0.4);
            }
        }
        return Ok(Some(format!("{text}\n(YouTube's search results for this are already open.)")));
    } else if HOME.is_match(&low) { act(h, &json!({"home": 1}), None)?;
    } else if BACK.is_match(&low) { act(h, &json!({"back": 1}), None)?;
    } else if let Some(m) = SCROLL.captures(&low) {
        let way = m.get(2).map_or(if &m[1] == "scroll" { "down" } else { "up" }, |d| d.as_str());
        let times = match m.get(3).map_or("", |t| t.as_str()) { "" | "once" | "one time" => 1, "twice" | "two times" => 2, "three times" => 3, "four times" => 4, "five times" => 5, t => t.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(1).min(20) };
        for i in 0..times {
            if STOP.load(SeqCst) { break; }
            if i > 0 { h.pause(0.6); }
            match (&m[1], way) { ("scroll", "up") => scroll(h, false)?, ("scroll", "down") => scroll(h, true)?, (_, "up") => flick(h, true)?, (_, "down") => flick(h, false)?, (_, d) => act(h, &json!({"swipe": d}), None)? }
        }
    } else if let Some(m) = NEXT.captures(&low) { flick(h, m.get(1).is_none_or(|m| m.as_str() == "next"))?;
    } else if let Some(m) = TAP.captures(&low) {
        h.act("shot 0")?;
        let words = h.words("0")?;
        let a = json!({"tap": m[1]});
        let Ok(at) = find(&a["tap"], &words) else { return Ok(Some(text.into())) };
        if !danger(&a, Some(&at), false).is_empty() { return Ok(Some(text.into())); }
        act(h, &a, Some(&at))?;
    } else { return Ok(Some(text.into())); }
    Ok(None)
}

pub fn command(h: &dyn Host, text: &str, apps: &HashMap<String, String>) {
    STOP.store(false, SeqCst);
    if user::FORGET.is_match(&text.trim().trim_matches(|c| " .!?".contains(c)).to_lowercase().replace('\u{2019}', "'")) { h.save("user.json", ""); return h.tell(json!({"say": "Done. I forgot what I learned about you.", "done": 1})); }
    let mut known = user::read(&h.load("user.json")); user::asked(&mut known, text, user::hour()); h.save("user.json", &known.to_string());
    let end = match quick(h, text, apps) {
        Ok(None) => json!({"status": "Done", "done": 1}),
        Ok(Some(rest)) => match carry_out(h, &rest) { Ok(say) => json!({"say": say, "done": 1}), Err(e) => { h.tell(json!({"status": e})); json!({"say": "Something went wrong, so I stopped.", "done": 1}) } },
        Err(e) => { h.tell(json!({"status": e})); json!({"say": "I couldn't reach the phone's controls. Check that the Hey Phone tunnel is on in WireGuard.", "done": 1}) }
    };
    h.tell(if STOP.swap(false, SeqCst) { json!({"say": "Stopped.", "done": 1}) } else { end });
}

const ONLY: &str = "\nReply with the JSON object only.";
fn judged(h: &dyn Host, request: &str, which: &str, rows: &[String]) -> Result<Vec<String>, String> {
    h.tell(json!({"status": format!("Choosing from {} rows…", rows.len())}));
    Ok(h.choose(&format!("The user's request: {}\nRows wanted: {}", request.lines().next().unwrap_or(""), if which.is_empty() { "the ones the request is about" } else { which }), rows)?.into_iter().filter_map(|i| rows.get(i).cloned()).collect())
}

fn carry_out(h: &dyn Host, request: &str) -> Result<String, String> {
    let (mut note, mut typed, mut retried, mut searching, mut fresh, mut doubted, mut failed) = (format!("User says: {request}"), false, false, false, false, false, false);
    let mut map = Map::read(&h.load("map.json")); let mut known = user::read(&h.load("user.json")); let mut list: Vec<String> = vec![]; // the rows read last, by number
    // Done before? Walk there without the AI, then let it read or finish from that screen.
    if map.walk(h, request)? { note += "\n(Already on the right page: answer or finish from here.)"; } else { map.forget(request); }
    note += &user::about(&known);
    let mut last: Option<(Vec<Word>, Vec<Value>)> = None; // the step before, kept once its result is seen
    'step: for _ in 0..25 {
        if STOP.load(SeqCst) { return Ok(String::new()); }
        for n in 0..3 { match h.act("shot 0") { Ok(()) => break, Err(e) if n == 2 => return Err(e), Err(_) => h.pause(1.0) } } // the connection comes back by itself
        // While the AI looks at the first picture, take and read a second: taps use the newest positions.
        let (raw, first, words) = std::thread::scope(|s| {
            let ai = s.spawn(|| h.think("0", &note));
            let first = s.spawn(|| h.words("0"));
            let words = h.act("shot 1").and_then(|_| h.words("1"));
            (ai.join().unwrap_or(Err("the AI step crashed".into())), first.join().unwrap_or(Err("reading crashed".into())), words)
        });
        let raw = match raw { Ok(r) => r, Err(e) if e == "no AI" => return Ok("I need the AI for that one, and it isn't connected.".into()), Err(e) if e.starts_with("Today's") || e.starts_with("Your OpenRouter") => return Ok(e), Err(e) => {
            h.tell(json!({"status": e})); if failed { return Ok("The AI didn't answer. Please try again.".into()); }
            failed = true; if !note.contains(ONLY) { note += ONLY; } h.pause(1.5); continue;
        } };
        failed = false;
        if STOP.load(SeqCst) { return Ok(String::new()); }
        let (first, mut words) = (first?, words?);
        if sliding(&first, &words) { words = settle(h, words)?; }
        if let Some((from, did)) = last.take() && !stayed(&from, &words) { map.learn(&from, &did, &words); }
        let plan: Value = match (raw.find('{'), raw.rfind('}')) { (Some(a), Some(b)) if a < b => serde_json::from_str(&raw[a..=b]).unwrap_or(Value::Null), _ => Value::Null };
        if !plan.is_object() { note = "That was not one JSON object. Try again.".into(); continue; }
        if plan["learn"].as_str().is_some_and(|f| user::learn(&mut known, f)) { h.save("user.json", &known.to_string()); h.tell(json!({"status": format!("Learned: {}", plan["learn"].as_str().unwrap_or(""))})); }
        let same = words.iter().filter(|w| first.iter().any(|f| f.0 == w.0)).count();
        if !retried && same * 3 < words.len().max(first.len()) { note = "The screen was still loading, so nothing was done. Here it is now.".into(); retried = true; continue; }
        retried = false; note = "Those actions ran, but may not have worked. Here is the screen now.".into();
        let none = vec![]; let (mut changed, mut asked, seen) = (false, false, words.clone());
        for a in plan["do"].as_array().unwrap_or(&none) {
            if STOP.load(SeqCst) { return Ok(String::new()); }
            if changed && (!a["tap"].is_null() || a["key"] == "enter") { h.pause(0.3); h.act("shot 1")?; words = h.words("1")?; words = settle(h, words)?; } // an earlier action changed the screen
            let locate = |w: &[Word]| if a["tap"].is_null() { Ok(None) } else { find(&a["tap"], w).map(Some) };
            let mut at = match locate(&words) { Ok(x) => x, Err(e) => { note = format!("Action {a} failed: {e}"); h.pause(0.3); continue 'step } };
            if let Some((_, _, near)) = &at { searching = near.iter().any(|t| t.trim().to_lowercase().starts_with("search")); fresh = searching; } // Enter in a search box sends nothing
            let risk = if a["pick"].is_array() || searching && a["key"] == "enter" && a["risky"].is_null() { String::new() } else { danger(a, at.as_ref(), typed) };
            if !risk.is_empty() {
                h.tell(json!({"say": format!("I'm about to {risk}. Should I?"), "ask": 1}));
                let reply = h.answer();
                if STOP.load(SeqCst) { return Ok(String::new()); }
                if !YES.is_match(&reply) { note = format!("The user did not approve that. They said: {reply}"); continue 'step; }
                h.act("shot 1")?; words = h.words("1")?; // the screen may have moved while they answered
                at = match locate(&words) { Ok(x) => x, Err(e) => { note = format!("The screen changed: {e}"); continue 'step } };
                let now = danger(a, at.as_ref(), typed);
                if now != risk { note = "The screen changed. Look again.".into(); continue 'step; }
            }
            let (mut names, mut at_end): (Option<Vec<String>>, bool) = (None, false); let mut took = String::new(); let mut total = list.len();
            if let Some(only) = a["collect"].as_str() {
                h.tell(json!({"status": "Reading the whole list…"})); let start = std::time::Instant::now(); let all = lists::collect(h, only)?; took = format!("Reading {} rows took {:.0} s. ", all.len(), start.elapsed().as_secs_f64());
                if STOP.load(SeqCst) { return Ok(String::new()); }
                h.tell(json!({"status": format!("Read {} rows", all.len())}));
                total = all.len();
                if let Some(which) = a["choose"].as_str().filter(|w| !w.trim().is_empty()) { match judged(h, request, which, &all) { Ok(v) => { names = Some(v); at_end = true; } Err(e) => { note = format!("Choosing from the list failed: {e}"); continue 'step; } } }
                else { note = format!("The whole list, {} rows{}. It is now scrolled to its end, so the screen shows only the last few. If you choose from it, judge every one of these rows from first to last and pick the number of each that fits, even if that is hundreds (pick asks the user, so do not ask yourself):\n{}", all.len(), if only.is_empty() { String::new() } else { format!(" marked {only}") }, all.iter().enumerate().map(|(i, r)| format!("{} {r}", i + 1)).collect::<Vec<_>>().join("\n")); list = all; continue 'step; }
            }
            if let Some(n) = a["pick"].as_array() {
                names = Some(if n.len() > 40 && !list.is_empty() { match judged(h, request, "", &list) { Ok(v) => v, Err(e) => { note = format!("Choosing from the list failed: {e}"); continue 'step; } } } else { n.iter().map(|n| { let t = n.as_str().map_or(n.to_string(), str::to_owned); t.parse::<usize>().ok().and_then(|i| list.get(i.wrapping_sub(1)).cloned()).unwrap_or(t) }).collect() });
            }
            if let Some(mut names) = names {
                names.retain(|n| !n.ends_with(" (selected)") && !key(n).contains("selectall")); if names.is_empty() { note = "No row fits that is not ticked already.".into(); continue 'step; }
                let short: Vec<&str> = names.iter().map(|n| n.split(" / ").next().unwrap_or(n)).collect(); let more = short.len().saturating_sub(8);
                if more > 0 { h.tell(json!({"status": short.join(", ")})); } // all of them, to read in the app
                let few = short[..short.len() - more].join(", ") + &if more > 0 { format!(" and {more} more") } else { String::new() };
                h.tell(json!({"say": format!("I'm about to select {}{}: {few}. Should I?", names.len(), if total > names.len() { format!(" of {total}") } else { String::new() }), "ask": 1}));
                let reply = h.answer();
                if STOP.load(SeqCst) { return Ok(String::new()); }
                if !YES.is_match(&reply) { note = format!("The user did not approve that. They said: {reply}"); continue 'step; }
                let start = std::time::Instant::now();
                note = match lists::pick(h, &names, at_end) { Ok(left) if left.is_empty() => "All of them are ticked now. Save it if the page has a Done or Save button.".into(), Ok(left) => format!("All are ticked but these, which were not found: {}. Do not look for them; save the rest if the page has a Done or Save button.", left.join(", ")), Err(e) => format!("Selecting failed: {e}") };
                note += &format!("\n({took}Ticking {} took {:.0} s.)", names.len(), start.elapsed().as_secs_f64()); // shown in the steps log
                continue 'step;
            }
            asked |= !risk.is_empty();
            if fresh && !a["type"].is_null() { h.act("key 4 2")?; fresh = false; } // select old search text, so typing replaces it
            if let Err(e) = act(h, a, at.as_ref()) { note = format!("Action {a} failed: {e}"); continue 'step; }
            typed |= !a["type"].is_null(); changed = true;
        }
        if let Some(q) = plan["ask"].as_str().filter(|q| !q.is_empty()) { h.tell(json!({"say": q, "ask": 1})); note = format!("The user answered: {}", h.answer()); continue; }
        let say = plan["say"].as_str().unwrap_or("");
        let did = plan["do"].as_array().unwrap_or(&none);
        if plan["done"] == true && !doubted && !asked && did.last().is_some_and(|a| !a["tap"].is_null() || !a["swipe"].is_null()) { // it says it is done: check before believing it
            h.pause(0.5); h.act("shot 1")?; let now = h.words("1")?;
            if seen.len() == now.len() && stayed(&seen, &now) && seen.iter().all(|w| now.iter().any(|v| v.0 == w.0)) { doubted = true; note = "Nothing on the screen changed, so that did not work. Try another way, or say done if it needed no visible change.".into(); continue; }
        }
        if !asked && !typed { last = Some((seen.clone(), did.clone())); }
        if plan["done"] == true {
            h.pause(if changed { 0.3 } else { 0.0 }); h.act("shot 1")?; let now = h.words("1")?;
            if let Some((from, did)) = last.take() && !stayed(&from, &now) { map.learn(&from, &did, &now); }
            if !asked && !typed { map.goal(request, &now); }
            h.save("map.json", &map.text()); return Ok(if say.is_empty() { "Done.".into() } else { say.into() });
        }
        if !say.is_empty() { h.tell(json!({"status": say})); }
        if changed { h.pause(0.35); }
    }
    Ok("That took too many steps, so I stopped.".into())
}

/// Open an app through the phone's Search. Enter only once its top result is this app.
pub fn search_open(h: &dyn Host, name: &str) -> Result<(), String> {
    h.act("search")?; h.pause(0.4);
    for (u, s) in name.chars().filter_map(usage).filter(|k| k.0 != 0x28) { h.act(&format!("key {u} {}", s as u8))?; }
    let offered = || -> Result<bool, String> { h.act("shot s")?; Ok(h.words("s")?.iter().any(|w| w.2 < 0.12 && key(&w.0).starts_with(&key(name)) && w.0.to_lowercase().trim_end().ends_with("open"))) };
    for _ in 0..5 {
        h.pause(0.15);
        if offered()? {
            h.act("key 40 0")?; h.pause(0.6);
            if offered()? { h.act("home")?; h.pause(0.4); } // it was in front already: Home uncovers it
            return Ok(());
        }
    }
    h.act("home")?; Err(format!("the phone's Search did not offer {name}"))
}

#[cfg(test)]
pub static ONE: Mutex<()> = Mutex::new(()); // STOP and OPENED are shared
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { did: Mutex<Vec<String>>, said: Mutex<Vec<Value>>, plans: Mutex<Vec<&'static str>>, words: Vec<Word>, reply: &'static str, stop_on_think: bool }
    impl Host for Fake {
        fn act(&self, c: &str) -> Result<(), String> { if !c.starts_with("shot") { self.did.lock().unwrap().push(c.into()); } Ok(()) }
        fn words(&self, _: &str) -> Result<Vec<Word>, String> { Ok(self.words.clone()) }
        fn think(&self, _: &str, _: &str) -> Result<String, String> { if self.stop_on_think { STOP.store(true, SeqCst); } let mut p = self.plans.lock().unwrap(); if p.is_empty() { Err("no AI".into()) } else { Ok(p.remove(0).into()) } }
        fn tell(&self, m: Value) { self.said.lock().unwrap().push(m) }
        fn answer(&self) -> String { self.reply.into() }
        fn pause(&self, _: f64) {}
    }
    fn go(text: &str, f: Fake) -> (Vec<String>, Vec<Value>) {
        let _g = ONE.lock().unwrap_or_else(|p| p.into_inner());
        let apps = ["Spotify", "YouTube", "YouTube Music", "Calculator"].iter().map(|n| (key(n), n.to_string())).collect();
        command(&f, text, &apps); (f.did.into_inner().unwrap(), f.said.into_inner().unwrap())
    }
    fn w(t: &str, x: f64, y: f64) -> Word { (t.into(), x, y) }

    #[test] fn simple_commands_need_no_ai() {
        assert_eq!(go("Open the calculator app please.", Fake::default()).0, ["open Calculator"]);
        assert_eq!(go("open YouTube music", Fake::default()).0, ["open YouTube Music"]);
        assert_eq!(go("Scroll down.", Fake::default()).0, ["scroll .5 .58 .5 .18 .25"]);
        assert_eq!(go("tap About", Fake { words: vec![w("About", 0.2, 0.3)], ..Default::default() }).0, ["tap 0.2000 0.3000"]);
    }
    #[test] fn spoken_ways_to_change_the_video() {
        let up = "drag .5 .72 .5 .26 .12"; let down = "drag .5 .3 .5 .76 .12";
        for t in ["Swipe up.", "swipe", "Swipe videos.", "swipe to the next video", "Next video.", "next", "skip this video", "go to the next TikTok", "Swipe up on TikTok."] { assert_eq!(go(t, Fake::default()).0, [up], "{t}"); }
        assert_eq!(go("swipe up three times", Fake::default()).0.len(), 3); assert_eq!(go("previous video", Fake::default()).0, [down]);
        for t in ["swipe up and like the video", "scroll until you see a dog", "next week's weather", "skip to the chorus"] { assert!(go(t, Fake::default()).0.is_empty(), "{t}"); }
        assert_eq!(go("scroll down", Fake { words: vec![w("Following", 0.4, 0.1), w("For You", 0.6, 0.1)], ..Default::default() }).0, ["scroll .5 .58 .5 .18 .25", up]); // it sprang back
    }
    #[test] fn a_false_done_is_caught() {
        let f = Fake { words: vec![w("Like", 0.9, 0.5)], plans: Mutex::new(vec![r#"{"do":[{"tap":"Like"}],"done":true}"#, r#"{"do":[],"say":"It did not work.","done":true}"#]), ..Default::default() };
        assert_eq!(go("like it", f).1.last().unwrap()["say"], "It did not work.");
    }
    #[test] fn without_ai_it_says_so() { let (did, said) = go("find my oldest photo", Fake::default()); assert!(did.is_empty() && said[0]["say"].as_str().unwrap().contains("isn't connected")); }
    #[test] fn send_needs_a_real_yes() {
        let f = |reply| Fake { words: vec![w("Send", 0.9, 0.5)], plans: Mutex::new(vec![r#"{"do":[{"tap":"Send"}],"done":true}"#, r#"{"do":[],"done":true}"#]), reply, ..Default::default() };
        for no in ["not sure", "no", "yes but wait", "no answer", ""] { assert!(go("text dad", f(no)).0.is_empty(), "{no}"); }
        assert_eq!(go("text dad", f("Yeah, go ahead.")).0, ["tap 0.9000 0.5000"]);
        assert!(go("tap send", f("no")).0.is_empty());
    }
    #[test] fn unlabeled_arrow_after_typing_asks_first() {
        let p = r#"{"do":[{"type":"Hi"},{"tap":[0.95,0.6],"icon":"blue arrow"}],"done":true}"#;
        let (did, said) = go("reply hi", Fake { plans: Mutex::new(vec![p, r#"{"do":[],"done":true}"#]), reply: "no", ..Default::default() });
        assert_eq!(did, ["key 11 1", "key 12 0"]); assert!(said[0]["say"].as_str().unwrap().contains("blue arrow"));
    }
    #[test] fn enter_after_typing_asks_unless_searching() {
        let p = r#"{"do":[{"type":"a"},{"key":"enter"}],"done":true}"#; let box_ = r#"{"do":[{"tap":"Search"},{"type":"a"},{"key":"enter"}],"done":true}"#; let end = r#"{"do":[],"done":true}"#;
        assert_eq!(go("x", Fake { plans: Mutex::new(vec![p, end]), reply: "no", ..Default::default() }).0.len(), 1);
        assert_eq!(go("x", Fake { plans: Mutex::new(vec![box_]), words: vec![w("Search", 0.5, 0.1)], ..Default::default() }).0, ["tap 0.5000 0.1000", "key 4 2", "key 4 0", "key 40 0"]);
        assert_eq!(go("x", Fake { plans: Mutex::new(vec![p, end]), words: vec![w("Search: shoes", 0.5, 0.1)], reply: "no", ..Default::default() }).0.len(), 1); // a comment page
    }
    #[test] fn enter_is_free_only_in_the_search_box_just_tapped() {
        let s = |to: &'static str| Fake { plans: Mutex::new(vec![to, r#"{"do":[],"done":true}"#]), words: vec![w("Search", 0.5, 0.9), w("iMessage", 0.4, 0.5)], reply: "no", ..Default::default() };
        assert!(go("x", s(r#"{"do":[{"tap":"Search"},{"type":"a"},{"key":"enter"}],"done":true}"#)).0.contains(&"key 40 0".to_owned()));
    }
    #[test] fn stop_prevents_the_next_action() {
        let (did, said) = go("x", Fake { plans: Mutex::new(vec![r#"{"do":[{"home":1}],"done":true}"#]), stop_on_think: true, ..Default::default() });
        assert!(did.is_empty()); assert_eq!(said.last().unwrap()["say"], "Stopped.");
    }
    #[test] fn a_sliding_list_is_noticed() {
        let at = |y| vec![w("General", 0.3, y), w("Off", 0.8, 0.1), w("Off", 0.8, 0.5)];
        assert!(sliding(&at(0.30), &at(0.33))); assert!(!sliding(&at(0.30), &at(0.301))); assert!(!sliding(&at(0.3), &[]));
    }
    #[test] fn repeated_text_lists_where_it_is() { assert!(find(&json!("Off"), &[w("Off", 0.8, 0.2), w("Off", 0.8, 0.5)]).unwrap_err().contains("[0.800,0.500]"));
        assert_eq!(find(&json!("General"), &[w("General", 0.8, 0.5), w("General", 0.8, 0.3)]).unwrap().1, 0.3);
        assert_eq!(find(&json!("jazz music"), &[w("jazz music", 0.3, 0.09), w("jazz music", 0.3, 0.2)]).unwrap().1, 0.2); }
    #[test] fn back_presses_the_arrow_when_the_swipe_is_ignored() {
        assert_eq!(go("Go back.", Fake { words: vec![w("General", 0.5, 0.3)], ..Default::default() }).0, ["back", "tap 0.078 0.087"]);
        assert_eq!(go("go back", Fake { words: vec![w("Cancel", 0.1, 0.09)], ..Default::default() }).0, ["back"]);
    }
    #[test] fn youtube_requests_go_straight_to_the_results() {
        let (did, _) = go("Search for Miles Davis on YouTube.", Fake { words: vec![w("OPEN", 0.88, 0.09)], plans: Mutex::new(vec![r#"{"do":[{"search":"a&b=c","on":"web"}],"done":true}"#]), ..Default::default() });
        assert_eq!(did, ["url https://www.youtube.com/results?search_query=Miles+Davis&sp=EgIQAQ%3D%3D", "tap 0.8800 0.0900", "url https://www.google.com/search?q=a%26b%3Dc"]);
    }
    #[test] fn playing_a_video_needs_no_ai() {
        let f = Fake { words: vec![w("OPEN", 0.88, 0.09), w("Miles Davis - So What", 0.4, 0.42), w("Miles Davis ▷18M 13y ago", 0.4, 0.45)], ..Default::default() };
        assert_eq!(go("play Miles Davis on YouTube", f).0[2], "tap 0.3 0.4500");
    }
    #[test] fn search_opens_only_the_right_app() {
        let open = |top| { let f = Fake { words: vec![w(top, 0.3, 0.07)], ..Default::default() }; let r = search_open(&f, "X"); (r.is_ok(), f.did.into_inner().unwrap()) };
        assert_eq!(open("x — Open"), (true, vec!["search".into(), "key 27 1".into(), "key 40 0".into(), "home".into()]));
        assert_eq!(open("x — Search Google"), (false, vec!["search".into(), "key 27 1".into(), "home".into()]));
    }
    #[test] fn never_closes_its_own_host() { assert!(go("x", Fake { plans: Mutex::new(vec![r#"{"do":[{"open":"com.kdt.livecontainer"}]}"#]), ..Default::default() }).0.is_empty()); }
}
