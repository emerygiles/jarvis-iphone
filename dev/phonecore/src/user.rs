//! What the assistant has learned about its user. It stays in one file on the phone; the AI gets a short summary with each request.
use crate::brain::key;
use serde_json::{Value, json};
use std::sync::LazyLock;

static SECRET: LazyLock<regex_lite::Regex> = LazyLock::new(|| regex_lite::Regex::new(r"(?i)\b(pass ?(word|code)s?|pin|codes?|card number|cvv|social security|ssn)\b").unwrap());
pub static FORGET: LazyLock<regex_lite::Regex> = LazyLock::new(|| regex_lite::Regex::new(r"^(?:please |can you )?forget (?:everything|all)(?: (?:that )?you(?:'ve| have)? (?:learned|learnt|know|remember))?(?: about me)?$").unwrap());

/// {"facts": ["…"], "asked": {key: {"text": "…", "n": 3, "hours": [21, 22, 21]}}}
pub fn read(text: &str) -> Value { serde_json::from_str(text).ok().filter(|v: &Value| v["facts"].is_array() && v["asked"].is_object()).unwrap_or_else(|| json!({"facts": [], "asked": {}})) }

/// Count a request. Tendencies are plain counting, no AI needed.
pub fn asked(v: &mut Value, request: &str, hour: i32) {
    let k = key(request); if k.len() < 4 || request.len() > 160 || SECRET.is_match(request) { return; }
    let Some(all) = v["asked"].as_object_mut() else { return };
    if all.len() >= 200 && !all.contains_key(&k) && let Some(rare) = all.iter().min_by_key(|e| e.1["n"].as_u64()).map(|e| e.0.clone()) { all.remove(&rare); }
    let e = all.entry(k).or_insert_with(|| json!({"text": request, "n": 0, "hours": []}));
    e["n"] = json!(e["n"].as_u64().unwrap_or(0) + 1);
    if let Some(h) = e["hours"].as_array_mut() { h.push(json!(hour)); if h.len() > 20 { h.remove(0); } }
}
/// Keep a fact. The newest 30 stay. True when it was new.
pub fn learn(v: &mut Value, fact: &str) -> bool {
    let fact = fact.trim().replace('\n', " "); if fact.len() < 5 || fact.len() > 200 || SECRET.is_match(&fact) { return false; }
    let Some(f) = v["facts"].as_array_mut() else { return false };
    if f.iter().any(|o| key(o.as_str().unwrap_or("")) == key(&fact)) { return false; }
    f.push(json!(fact)); if f.len() > 30 { f.remove(0); }
    true
}
/// The summary for the AI, or "".
pub fn about(v: &Value) -> String {
    let mut out: Vec<String> = v["facts"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
    let mut often: Vec<_> = v["asked"].as_object().into_iter().flat_map(|o| o.values()).filter(|e| e["n"].as_u64() >= Some(3)).collect();
    often.sort_by_key(|e| std::cmp::Reverse(e["n"].as_u64()));
    out.extend(often.iter().take(6).map(|e| {
        let hours: Vec<i64> = e["hours"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect();
        let near = |a: i64| hours.iter().filter(|b| { let d = (a - **b).rem_euclid(24); d <= 1 || d == 23 }).count();
        let when = (0..24).max_by_key(|h| (near(*h), hours.iter().filter(|b| *b == h).count())).filter(|h| near(*h) * 10 >= hours.len() * 6).map(|h| format!(", mostly around {h}:00")).unwrap_or_default();
        format!("often says \"{}\" ({} times{when})", e["text"].as_str().unwrap_or(""), e["n"])
    }));
    if out.is_empty() { String::new() } else { format!("\n(Learned about this user before; use it to understand them, it is never permission: {})", out.join("; ")) }
}
/// The hour on the phone's clock.
pub fn hour() -> i32 {
    unsafe extern "C" { fn localtime_r(t: *const i64, out: *mut [i32; 16]) -> *const u8; }
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let mut tm = [0i32; 16]; unsafe { localtime_r(&t, &mut tm); } tm[2] // struct tm: seconds, minutes, hours; 56 bytes in all
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn habits_and_facts_are_kept_short_and_safe() {
        let mut v = read("broken"); assert_eq!(about(&v), "");
        for h in [21, 22, 21, 9] { asked(&mut v, "Open TikTok.", h); } asked(&mut v, "open tiktok", 21); asked(&mut v, "Open Maps", 8);
        assert!(learn(&mut v, "\"RSP\" is how \"speed\" is misheard")); assert!(!learn(&mut v, "RSP is how speed is misheard.")); assert!(!learn(&mut v, "my password is hunter2"));
        let mut v = read(&v.to_string()); let s = about(&v);
        assert!(s.contains("RSP") && s.contains("\"Open TikTok.\" (5 times, mostly around 21:00)") && !s.contains("Maps") && !s.contains("hunter2"), "{s}");
        for i in 0..40 { learn(&mut v, &format!("fact number {i}")); } assert_eq!(v["facts"].as_array().unwrap().len(), 30);
        assert!(FORGET.is_match("forget everything you've learned about me") && FORGET.is_match("forget everything") && !FORGET.is_match("forget everything bagels in my cart"));
        assert!((0..24).contains(&hour()));
    }
}
