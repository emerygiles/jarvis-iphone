//! The discrete maths that saves AI calls.
//! Sets: read a whole list by scrolling until a page adds nothing new, filter it here, and show it to the AI once.
//! Graphs: screens are nodes, actions are edges. A request done before is replayed along the shortest path, with no AI.
use crate::brain::{Host, STOP, Word, act, danger, find, key, settle, sliding, stayed};
use serde_json::{Value, json};
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::Ordering::SeqCst;

/// Texts close together are one row of a list. Rows cut off at the top or bottom are left for the next page.
fn rows(words: &[Word]) -> Vec<Vec<Word>> {
    let mut w: Vec<Word> = words.iter().filter(|w| w.2 > 0.1 && w.2 < 0.93).cloned().collect(); w.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut out: Vec<Vec<Word>> = vec![];
    for x in w { match out.last_mut() { Some(r) if x.2 - r[r.len() - 1].2 < 0.028 => r.push(x), _ => out.push(vec![x]) } }
    out.retain(|r| r[0].2 > 0.14 && r[r.len() - 1].2 < 0.89);
    out
}
fn page(h: &dyn Host) -> Result<Vec<Word>, String> {
    for _ in 0..8 {
        h.act("shot 1")?; let words = settle(h, h.words("1")?)?;
        if !banner(&words) { return Ok(words); }
        h.pause(1.0); // a notification covers rows, and a tap could open it: it leaves by itself
    }
    Err("a notification is covering the top of the list".into())
}
/// The same for a list that should be at rest already: both pictures are read at once.
fn quick_page(h: &dyn Host) -> Result<Vec<Word>, String> {
    h.act("shot 1")?; h.act("shot 2")?;
    let (a, b) = std::thread::scope(|s| { let a = s.spawn(|| h.words("1")); let b = h.words("2"); (a.join().unwrap_or(Err("reading crashed".into())), b) });
    let (a, b) = (a?, b?); if sliding(&a, &b) || banner(&b) { page(h) } else { Ok(b) }
}
fn banner(words: &[Word]) -> bool { words.iter().any(|w| w.1 > 0.75 && w.2 > 0.04 && w.2 < 0.16 && key(&w.0) == "now") }
/// Letters the reader mixes up count as the same.
fn alike(s: &str) -> String { key(s).replace(['i', 'l', 'j'], "1").replace('o', "0") }
fn step(h: &dyn Host, down: bool) -> Result<(), String> { h.act(if down { "scroll .5 .84 .5 .22 .14" } else { "scroll .5 .22 .5 .84 .14" })?; h.pause(0.15); Ok(()) }
/// Back to the start of the list: a tap on the status bar does it in most apps, flicks in the rest.
fn top(h: &dyn Host) -> Result<(), String> {
    h.act("tap 0.9000 0.0280")?; h.pause(0.6);
    let mut before = page(h)?;
    for _ in 0..60 {
        if STOP.load(SeqCst) { break; }
        h.act("drag .5 .3 .5 .85 .08")?; h.pause(0.5); let now = page(h)?;
        if stayed(&before, &now) { break; }
        before = now;
    }
    Ok(())
}
const TICK: &str = " (selected)";
fn ticked(r: &[Word]) -> bool { r.iter().any(|w| w.0.ends_with(TICK)) }

/// Every row of the list on screen, once. `only` keeps rows that have exactly that label, such as "Friends".
pub fn collect(h: &dyn Host, only: &str) -> Result<Vec<String>, String> {
    let (mut seen, mut out, mut dry) = (HashSet::new(), vec![], 0);
    top(h)?;
    std::thread::scope(|s| {
        let mut reading = VecDeque::new(); // reading a picture is slower than scrolling, so up to 3 are read at once
        for i in 0..300 { // shortcut: about 2,400 rows, raise it for longer lists
            if STOP.load(SeqCst) { break; }
            let now = ["1", "2", "3", "4"][i % 4]; if i > 0 { h.act(&format!("shot {now}"))?; }
            reading.push_back(s.spawn(move || h.words(now)));
            step(h, true)?;
            if reading.len() < 3 { continue; }
            let words = reading.pop_front().unwrap().join().unwrap_or(Err("reading crashed".into()))?;
            if keep(&words, only, &mut seen, &mut out) { dry = 0 } else { dry += 1; if dry == 3 { return Ok(()); } h.pause(0.5); } // it may still be loading more
        }
        Ok::<(), String>(())
    })?;
    Ok(out)
}
/// Add the rows not seen before. False when the page had none.
fn keep(words: &[Word], only: &str, seen: &mut HashSet<String>, out: &mut Vec<String>) -> bool {
    let mut new = false;
    for mut r in rows(words) {
        let tick = ticked(&r); r.retain(|w| !w.0.ends_with(TICK));
        r.sort_by(|a, b| (a.1 > 0.6).cmp(&(b.1 > 0.6))); // the name first, its button last
        let left: Vec<&str> = r.iter().filter(|w| w.1 <= 0.6).map(|w| w.0.as_str()).collect(); if left.is_empty() { continue; }
        let id = |s: &str| { let k = alike(s); if k.is_empty() { s.to_owned() } else { k } };
        // Names in fancy letters are read a little differently each time; the account name under them is not.
        let known = match left[..] { [n, .., account] if !account.contains(' ') => id(n).chars().take(3).collect::<String>() + "/" + &id(account), _ => id(&left.join(" ")) };
        if !seen.insert(known) { continue; }
        new = true;
        if only.is_empty() || r.iter().any(|w| key(&w.0) == key(only)) { out.push(r.iter().map(|w| w.0.as_str()).filter(|t| only.is_empty() || key(t) != key(only)).collect::<Vec<_>>().join(" / ") + if tick { TICK } else { "" }); }
    }
    new
}

/// The list did not go further. By its texts, not their places: past its end a list springs back and is still moving.
fn same_rows(a: &[Word], b: &[Word]) -> bool {
    let texts = |w: &[Word]| rows(w).into_iter().flatten().map(|w| alike(w.0.trim_end_matches(TICK))).collect::<HashSet<_>>();
    let (a, b) = (texts(a), texts(b)); !a.is_empty() && a.intersection(&b).count() * 10 >= a.len().max(b.len()) * 8
}

/// Tick each of these rows in a list with tick boxes; rows already ticked stay as they are. A name can be a whole row as `collect` gave it.
/// `at_end`: the list was just read to its end, so going up once passes every row. Returns the ones that are not ticked in the end.
pub fn pick(h: &dyn Host, names: &[String], at_end: bool) -> Result<Vec<String>, String> {
    let is = |r: &[Word], n: &str| n.trim_end_matches(TICK).split(" / ").all(|p| r.iter().any(|w| w.0 == p || alike(&w.0) == alike(p) && !key(p).is_empty()));
    let label = |r: &[Word]| r.iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" / ");
    let has_tick = |now: &[Word], n: &str| rows(now).iter().any(|r| ticked(r) && is(r, n));
    let (mut left, mut sure, mut tapped) = (names.to_vec(), false, HashSet::new());
    std::thread::scope(|s| -> Result<(), String> {
        for (pass, down) in [false, true].into_iter().enumerate() {
            if pass == 1 && at_end && !left.iter().any(|n| tapped.contains(n)) { break; } // the rest were never seen; only a missed tap is worth going back for
            let (mut dry, mut before) = (0, vec![]);
            let mut check: Option<std::thread::ScopedJoinHandle<Result<Vec<Word>, String>>> = None; // the last page's ticks, read while the list already moves on
            for _ in 0..300 {
                let words = quick_page(h)?;
                if let Some(c) = check.take() {
                    let now = c.join().unwrap_or(Err("reading crashed".into()))?;
                    if !banner(&now) && !same_rows(&before, &now) { return Err("tapping a row opened another page or moved the list, so check what happened".into()); }
                    left.retain(|n| !has_tick(&now, n)); // counts only once its tick is seen
                }
                left.retain(|n| !has_tick(&words, n));
                if left.is_empty() || STOP.load(SeqCst) { return Ok(()); }
                if same_rows(&before, &words) { dry += 1; if dry == 2 { break; } } else { dry = 0; }
                let mut todo: Vec<_> = rows(&words).into_iter().filter(|r| !ticked(r) && left.iter().any(|n| is(r, n))).collect();
                tapped.extend(left.iter().filter(|n| todo.iter().any(|r| is(r, n))).cloned());
                if !sure && !todo.is_empty() { // the first one alone: is this really a list with tick boxes?
                    let one = todo.remove(0); h.act(&format!("tap {:.4} {:.4}", one[0].1, one[0].2))?; h.pause(0.3);
                    let mut now = page(h)?;
                    for _ in 0..3 { if !stayed(&words, &now) || has_tick(&now, &label(&one)) { break; } h.pause(0.7); now = page(h)?; } // a tick can be slow to show
                    if !stayed(&words, &now) { return Err("tapping a row opened another page or moved the list, so check what happened".into()); }
                    if !has_tick(&now, &label(&one)) { return Err("one row was tapped but no tick can be seen, so look at the screen before going on".into()); }
                    left.retain(|n| !has_tick(&now, n)); sure = true;
                }
                for r in &todo {
                    if STOP.load(SeqCst) { return Ok(()); }
                    h.act(&format!("tap {:.4} {:.4}", r[0].1, r[0].2))?; h.pause(0.03);
                }
                if !todo.is_empty() { h.pause(0.15); h.act("shot 3")?; check = Some(s.spawn(|| h.words("3"))); }
                before = words; step(h, down)?;
            }
        }
        Ok(())
    })?;
    Ok(left)
}

/// A screen is known by its texts without digits, since counts and clocks change.
fn mark(words: &[Word]) -> Vec<String> {
    let mut m: Vec<String> = words.iter().filter(|w| w.2 > 0.055 && w.0.len() < 40 && !w.0.contains(|c: char| c.is_ascii_digit())).map(|w| key(&w.0)).filter(|k| k.len() > 2).collect();
    m.sort(); m.dedup(); m.truncate(24); m
}
fn same(a: &[String], b: &[String]) -> bool { // Jaccard similarity of the two sets
    let both = a.iter().filter(|t| b.contains(t)).count(); both > 0 && both * 10 >= (a.len() + b.len() - both) * 6
}

/// {"nodes": [[texts]], "edges": [[from or -1 for anywhere, actions, to]], "goals": {request: node}}
pub struct Map(Value);
impl Map {
    pub fn read(text: &str) -> Map { let v: Value = serde_json::from_str(text).unwrap_or(Value::Null); Map(if v["nodes"].is_array() && v["edges"].is_array() && v["goals"].is_object() { v } else { json!({"nodes": [], "edges": [], "goals": {}}) }) }
    pub fn text(&self) -> String { self.0.to_string() }
    fn place(&self, m: &[String]) -> Option<usize> {
        self.0["nodes"].as_array()?.iter().position(|n| same(&n.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>(), m))
    }
    fn node(&mut self, words: &[Word]) -> Option<usize> {
        let m = mark(words); if m.len() < 3 { return None; }
        if let Some(i) = self.place(&m) { return Some(i); }
        let n = self.0["nodes"].as_array_mut()?; if n.len() >= 400 { return None; } // shortcut: old screens are never forgotten, add that if it fills up
        n.push(json!(m)); Some(n.len() - 1)
    }
    /// Remember one step that worked: only steps that can be found again by their text.
    pub fn learn(&mut self, from: &[Word], did: &[Value], to: &[Word]) {
        let plain = !did.is_empty() && did.iter().all(|a| (a["tap"].is_string() || a["open"].is_string() || a["type"].is_string() || a["key"] == "enter" || !a["back"].is_null() || !a["wait"].is_null()) && a["risky"].is_null());
        if !plain { return; }
        let anywhere = did[0]["open"].is_string();
        let (Some(a), Some(b)) = (if anywhere { Some(usize::MAX) } else { self.node(from) }, self.node(to)) else { return };
        if a == b { return; }
        let e = json!([if anywhere { -1 } else { a as i64 }, did, b]);
        if let Some(v) = self.0["edges"].as_array_mut() && !v.contains(&e) { v.push(e); }
    }
    pub fn goal(&mut self, request: &str, at: &[Word]) { if let Some(n) = self.node(at) { self.0["goals"][key(request)] = json!(n); } }
    pub fn forget(&mut self, request: &str) { if let Some(g) = self.0["goals"].as_object_mut() { g.remove(&key(request)); } }
    /// Shortest path (breadth first) from this screen to where the request ended last time.
    fn path(&self, request: &str, here: &[Word]) -> Option<Vec<(Value, usize)>> {
        let goal = self.0["goals"][key(request)].as_u64()? as usize;
        let start = self.place(&mark(here)).map_or(-1, |n| n as i64);
        let edges = self.0["edges"].as_array()?;
        let mut from: std::collections::HashMap<i64, (i64, usize)> = Default::default(); let mut todo = VecDeque::from([start]);
        while let Some(n) = todo.pop_front() {
            if n == goal as i64 { let (mut p, mut n) = (vec![], n); while n != start { let (b, e) = from[&n]; p.push((edges[e][1].clone(), n as usize)); n = b; } p.reverse(); return Some(p); }
            for (i, e) in edges.iter().enumerate() {
                let (Some(a), Some(b)) = (e[0].as_i64(), e[2].as_i64()) else { continue };
                if (a == n || a == -1) && b != start && !from.contains_key(&b) { from.insert(b, (n, i)); todo.push_back(b); }
            }
        }
        None
    }
    /// Walk to the request's screen. False when there is no known way or a step went differently: the AI takes over from there.
    pub fn walk(&self, h: &dyn Host, request: &str) -> Result<bool, String> {
        let Some(way) = self.path(request, &page(h)?) else { return Ok(false) };
        for (did, to) in way {
            let mut fresh = false;
            for a in did.as_array().into_iter().flatten() {
                if STOP.load(SeqCst) { return Ok(false); }
                let mut at = None;
                if !a["tap"].is_null() {
                    h.pause(0.2); let Ok(p) = find(&a["tap"], &page(h)?) else { return Ok(false) };
                    fresh = p.2.iter().any(|t| t.trim().to_lowercase().starts_with("search")); at = Some(p);
                }
                if !(fresh && a["key"] == "enter") && !danger(a, at.as_ref(), !fresh).is_empty() { return Ok(false); } // the AI's path asks the user first
                if fresh && !a["type"].is_null() { h.act("key 4 2")?; }
                act(h, a, at.as_ref())?;
            }
            let mut there = false;
            for _ in 0..4 { h.pause(0.35); if self.place(&mark(&page(h)?)) == Some(to) { there = true; break; } }
            if !there { return Ok(false); }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    fn w(t: &str, x: f64, y: f64) -> Word { (t.into(), x, y) }
    /// A list of people, five to a page, and an app with a few pages.
    struct Fake { people: Vec<(&'static str, &'static str)>, top: Mutex<usize>, at: Mutex<String>, did: Mutex<Vec<String>>, on: Mutex<Vec<&'static str>>, pics: Mutex<std::collections::HashMap<String, usize>>, bounce: Mutex<bool>, miss: Mutex<usize> }
    impl Fake { fn new(at: &str) -> Fake { Fake { people: vec![], top: Mutex::new(0), at: Mutex::new(at.into()), did: Mutex::new(vec![]), on: Mutex::new(vec![]), pics: Default::default(), bounce: Default::default(), miss: Default::default() } } }
    fn screen(n: &str) -> Vec<Word> { match n { "home" => vec![w("Photos", 0.2, 0.2), w("Mail", 0.4, 0.2), w("Maps", 0.6, 0.2)], "app" => vec![w("General", 0.3, 0.3), w("Display", 0.3, 0.4), w("Battery", 0.3, 0.5)],
        "display" => vec![w("Light", 0.3, 0.3), w("Dark (selected)", 0.7, 0.3), w("Text Size", 0.3, 0.5)], _ => vec![w("Something", 0.1, 0.3), w("Else", 0.1, 0.4), w("Here", 0.1, 0.5)] } }
    impl Host for Fake {
        fn act(&self, c: &str) -> Result<(), String> {
            if let Some(n) = c.strip_prefix("shot ") { self.pics.lock().unwrap().insert(n.into(), *self.top.lock().unwrap()); return Ok(()); }
            self.did.lock().unwrap().push(c.into());
            let mut t = self.top.lock().unwrap(); let end = self.people.len().saturating_sub(5);
            if let Some(y) = c.strip_prefix("tap 0.3000 ").filter(|_| !self.people.is_empty() && { let mut m = self.miss.lock().unwrap(); *m = m.wrapping_sub(1); *m != 0 }) { let n = self.people[*t + ((y.parse::<f64>().unwrap() - 0.2) * 10.0).round() as usize].0; let mut on = self.on.lock().unwrap(); if on.contains(&n) { on.retain(|x| *x != n) } else { on.push(n) } }
            if c.starts_with("scroll") { *self.bounce.lock().unwrap() = *t == if c.starts_with("scroll .5 .84") { end } else { 0 }; }
            if c.starts_with("scroll .5 .84") { *t = (*t + 3).min(end); } else if c.starts_with("scroll") || c.starts_with("drag") { *t = t.saturating_sub(3); }
            let mut at = self.at.lock().unwrap(); if c == "open Settings" { *at = "app".into() } else if c == "tap 0.3000 0.4000" && *at == "app" { *at = "display".into() }
            Ok(())
        }
        fn words(&self, pic: &str) -> Result<Vec<Word>, String> {
            if self.people.is_empty() { return Ok(screen(&self.at.lock().unwrap())); }
            let off = if std::mem::take(&mut *self.bounce.lock().unwrap()) { 0.03 } else { 0.0 }; // past its end a list springs back
            let t = self.pics.lock().unwrap()[pic]; let on = self.on.lock().unwrap();
            Ok(self.people[t..(t + 5).min(self.people.len())].iter().enumerate().flat_map(|(i, p)| { let y = 0.2 + off + 0.1 * i as f64; let mut r = vec![w(p.0, 0.3, y), w(&format!("@{}", p.0), 0.3, y + 0.02), w(p.1, 0.85, y + 0.01)]; if on.contains(&p.0) { r.push(w(&format!("{} (selected)", p.0), 0.93, y + 0.01)); } r }).collect())
        }
        fn think(&self, _: &str, _: &str) -> Result<String, String> { if self.people.is_empty() { return Err("no AI".into()); }
            Ok(if self.on.lock().unwrap().is_empty() { r#"{"do":[{"collect":"","choose":"short names"}],"done":false}"# } else { r#"{"do":[],"done":true,"say":"ok"}"# }.into()) }
        fn choose(&self, _: &str, rows: &[String]) -> Result<Vec<usize>, String> { Ok((0..rows.len()).filter(|i| rows[*i].starts_with("Jo") || rows[*i].starts_with("Bob")).collect()) }
        fn tell(&self, m: Value) { if m["ask"] == 1 { self.did.lock().unwrap().push(m["say"].as_str().unwrap().into()); } } fn answer(&self) -> String { "yes".into() } fn pause(&self, _: f64) {}
    }
    const PEOPLE: [&str; 11] = ["Ann", "Bob", "Cat", "Dee", "Eve", "Fay", "Gus", "Hal", "Ivy", "Jo", "Kim"];
    fn list() -> Fake { Fake { people: PEOPLE.iter().enumerate().map(|(i, n)| (*n, if i % 2 == 0 { "Friends" } else { "Following" })).collect(), ..Fake::new("") } }
    #[test] fn a_whole_list_is_read_once_and_filtered() {
        let _g = crate::brain::ONE.lock(); STOP.store(false, SeqCst);
        assert_eq!(collect(&list(), "").unwrap().len(), 11);
        assert_eq!(collect(&list(), "Friends").unwrap(), ["Ann", "Cat", "Eve", "Gus", "Ivy", "Kim"].map(|n| format!("{n} / @{n}")));
    }
    #[test] fn picks_each_name_once_and_reports_the_missing() {
        let _g = crate::brain::ONE.lock(); STOP.store(false, SeqCst); let f = list(); *f.top.lock().unwrap() = 5; f.on.lock().unwrap().push("Ann");
        assert_eq!(collect(&f, "").unwrap()[0], "Ann / @Ann / Friends (selected)"); *f.top.lock().unwrap() = 0;
        assert_eq!(pick(&f, &["Kim".into(), "Bob / @Bob / Following".into(), "Ann".into(), "Zed".into()], false).unwrap(), ["Zed"]);
        assert_eq!(*f.on.lock().unwrap(), ["Ann", "Bob", "Kim"]); // Ann was ticked already and stays so
        assert_eq!(f.did.lock().unwrap().iter().filter(|c| c.starts_with("tap 0.3")).count(), 2);
        let n = f.did.lock().unwrap().iter().filter(|c| c.starts_with("scroll")).count(); assert!(n < 25, "scrolled {n} times"); // it notices both ends
    }
    #[test] fn choosing_asks_once_then_ticks_only_those() {
        let _g = crate::brain::ONE.lock(); let f = list(); crate::brain::command(&f, "tick the short names", &Default::default());
        let mut on = f.on.lock().unwrap().clone(); on.sort(); assert_eq!(on, ["Bob", "Jo"]);
        assert_eq!(f.did.lock().unwrap().iter().filter(|c| c.starts_with("I'm about")).collect::<Vec<_>>(), ["I'm about to select 2 of 11: Bob, Jo. Should I?"]);
    }
    #[test] fn a_missed_tap_is_made_up_for() {
        let _g = crate::brain::ONE.lock(); STOP.store(false, SeqCst);
        for miss in 2..=11 {
            let f = list(); *f.top.lock().unwrap() = 6; *f.miss.lock().unwrap() = miss;
            assert_eq!(pick(&f, &PEOPLE.map(String::from), true).unwrap(), Vec::<String>::new()); assert_eq!(f.on.lock().unwrap().len(), 11, "missed {miss}");
        }
    }
    #[test] fn a_notification_is_noticed() { assert!(banner(&[w("Venmo", 0.2, 0.08), w("now", 0.9, 0.08)]) && !banner(&[w("now", 0.3, 0.4)])); }
    #[test] fn a_known_request_takes_the_shortest_way_without_ai() {
        let _g = crate::brain::ONE.lock(); STOP.store(false, SeqCst);
        let mut m = Map::read("broken"); let ask = "Is dark mode on?";
        m.learn(&screen("home"), &[json!({"open": "Settings"})], &screen("app"));
        m.learn(&screen("app"), &[json!({"tap": "Display"})], &screen("display"));
        m.learn(&screen("app"), &[json!({"tap": [0.5, 0.5]})], &screen("home")); // by position: not kept
        m.goal(ask, &screen("display")); let m = Map::read(&m.text());
        let go = |at: &str, ask: &str| { let f = Fake::new(at); let r = m.walk(&f, ask).unwrap(); (r, f.did.into_inner().unwrap()) };
        assert_eq!(go("elsewhere", "is dark mode on"), (true, vec!["open Settings".into(), "tap 0.3000 0.4000".into()])); // a screen it has never seen
        assert_eq!(go("app", ask), (true, vec!["tap 0.3000 0.4000".into()])); // already halfway
        assert_eq!(go("display", ask), (true, vec![])); assert_eq!(go("home", "something new"), (false, vec![]));
    }
    #[test] fn risky_steps_are_never_replayed() {
        let _g = crate::brain::ONE.lock(); STOP.store(false, SeqCst); let mut m = Map::read("");
        m.learn(&screen("home"), &[json!({"tap": "Photos", "risky": "x"})], &screen("app")); m.goal("a", &screen("app")); assert!(m.path("a", &screen("home")).is_none());
        let send = vec![w("Send", 0.9, 0.5), w("Hello", 0.2, 0.3), w("Dad", 0.5, 0.2)]; m.learn(&send, &[json!({"tap": "Send"})], &screen("app"));
        struct S(Vec<Word>, Mutex<usize>); impl Host for S { fn act(&self, c: &str) -> Result<(), String> { if c.starts_with("tap") { *self.1.lock().unwrap() += 1; } Ok(()) } fn words(&self, _: &str) -> Result<Vec<Word>, String> { Ok(self.0.clone()) }
            fn think(&self, _: &str, _: &str) -> Result<String, String> { Err("".into()) } fn tell(&self, _: Value) {} fn answer(&self) -> String { "".into() } fn pause(&self, _: f64) {} }
        let s = S(send, Mutex::new(0)); assert!(!m.walk(&s, "a").unwrap()); assert_eq!(*s.1.lock().unwrap(), 0);
    }
}
