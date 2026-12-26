//! Time the phone's AI on made-up screens: ask AI.TXT PICTURE_BASE64_FILE < lines of JSON [name, note, [[text,x,y],...]]
use phonecore::{ai, brain::Word};
use std::{io::{BufRead, Write}, process::{Command, Stdio}, time::Instant};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let services = ai::services(&std::fs::read_to_string(&a[1]).unwrap());
    let names: Vec<String> = "settings photos messages calculator spotify youtube safari maps clock notes camera weather".split(' ').map(str::to_owned).chain((0..173).map(|i| format!("sampleapp{i}"))).collect();
    for l in std::io::stdin().lock().lines() {
        let (name, note, words): (String, String, Vec<Word>) = serde_json::from_str(&l.unwrap()).unwrap();
        let t = Instant::now();
        let r = ai::think(&services, &names, &note, &words, || std::fs::read_to_string(&a[2]).ok(), |to, body| {
            let (url, key) = to.split_once(' ')?; let t = Instant::now();
            let mut c = Command::new("curl").args(["-s", "-m", "25", "-K", "-", "-H", "Content-Type: application/json", "--data-raw", body, url]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
            c.stdin.take()?.write_all(format!("header = \"Authorization: Bearer {key}\"\n").as_bytes()).ok()?;
            let o = c.wait_with_output().ok()?; let s = String::from_utf8_lossy(&o.stdout).into_owned();
            let u: serde_json::Value = serde_json::from_str(&s).unwrap_or_default(); if !u["error"].is_null() { println!("      ERROR {}", u["error"]); }
            println!("      call {:.2}s {} {} in={} out={} cost=${}", t.elapsed().as_secs_f64(), url.split('/').nth(2)?, u["provider"], u["usage"]["prompt_tokens"], u["usage"]["completion_tokens"], u["usage"]["cost"]); println!("           cache read={} write={}", u["usage"]["prompt_tokens_details"]["cached_tokens"], u["usage"]["prompt_tokens_details"]["cache_write_tokens"]);
            if s.is_empty() { None } else { Some(s) }
        });
        println!("{name:12} {:.2}s {r:?}", t.elapsed().as_secs_f64());
    }
}
