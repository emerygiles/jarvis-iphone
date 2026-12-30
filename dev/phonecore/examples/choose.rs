//! Judge a list with the phone's AI: choose AI.TXT WANT < one row per line
use phonecore::ai; use std::{io::{Read, Write}, process::{Command, Stdio}, time::Instant};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let services = ai::services(&std::fs::read_to_string(&a[1]).unwrap());
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap(); let rows: Vec<String> = s.lines().map(str::to_owned).collect();
    let t = Instant::now();
    let r = ai::choose(&services, &a[2], &rows, |to, body| {
        let (url, key) = to.split_once(' ')?;
        let mut c = Command::new("curl").args(["-s", "-m", "25", "-K", "-", "-H", "Content-Type: application/json", "--data-raw", body, url]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
        c.stdin.take()?.write_all(format!("header = \"Authorization: Bearer {key}\"\n").as_bytes()).ok()?;
        let o = String::from_utf8_lossy(&c.wait_with_output().ok()?.stdout).into_owned(); let v: serde_json::Value = serde_json::from_str(&o).unwrap_or_default();
        eprintln!("{:.1}s out={} cost={} {}", t.elapsed().as_secs_f64(), v["usage"]["completion_tokens"], v["usage"]["cost"], v["error"]); Some(o)
    });
    match r { Ok(v) => { eprintln!("{} of {} in {:.1}s", v.len(), rows.len(), t.elapsed().as_secs_f64()); for (i, r) in rows.iter().enumerate() { println!("{} {r}", if v.contains(&i) { "+" } else { "-" }); } }, Err(e) => println!("ERR {e}") }
}
