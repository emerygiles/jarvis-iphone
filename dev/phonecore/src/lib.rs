//! The phone's own end of a WireGuard tunnel. Packets the WireGuard app sends to PEER come straight back
//! as if from another device, so an app can reach this phone's developer services. Nothing leaves the phone.
pub mod ai;
pub mod brain;
pub mod core;
pub mod lists; pub mod user;
pub mod switches;
use boringtun::noise::{Tunn, TunnResult};
use boringtun::x25519::{PublicKey, StaticSecret};
use std::{net::UdpSocket, time::Duration};

pub const PHONE: [u8; 4] = [10, 7, 1, 1];
pub const PEER: [u8; 4] = [10, 7, 0, 1];

/// Swap source and destination of an IPv4 packet for PEER. The checksums stay valid because both are plain sums.
pub fn reflect(p: &mut [u8]) -> bool {
    if p.len() < 20 || p[0] >> 4 != 4 || p[12..16] != PHONE || p[16..20] != PEER { return false; }
    let (a, b) = p[12..20].split_at_mut(4);
    a.swap_with_slice(b);
    true
}

pub fn serve(sock: UdpSocket, private: [u8; 32], phone_public: [u8; 32]) -> std::io::Result<()> {
    let mut t = Tunn::new(StaticSecret::from(private), PublicKey::from(phone_public), None, None, 1, None);
    sock.set_read_timeout(Some(Duration::from_millis(250)))?;
    let (mut inb, mut plain, mut out, mut client) = (vec![0; 65536], vec![0; 65536], vec![0; 65536], None);
    loop {
        match sock.recv_from(&mut inb) {
            Ok((n, from)) => {
                let mut next: &[u8] = &inb[..n];
                loop {
                    match t.decapsulate(None, next, &mut plain) {
                        TunnResult::WriteToNetwork(b) => { client = Some(from); let _ = sock.send_to(b, from); next = &[]; continue; }
                        TunnResult::WriteToTunnelV4(p, _) => {
                            client = Some(from); // only an authenticated sender becomes the client
                            if reflect(p) && let TunnResult::WriteToNetwork(b) = t.encapsulate(p, &mut out) { let _ = sock.send_to(b, from); }
                        }
                        _ => {}
                    }
                    break;
                }
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => return Err(e),
        }
        if let (TunnResult::WriteToNetwork(b), Some(c)) = (t.update_timers(&mut out), client) { let _ = sock.send_to(b, c); }
    }
}

/// Start the tunnel end on this phone only. Returns 0, or -1 if the port is taken.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_tunnel_start(private: *const u8, phone_public: *const u8, port: u16) -> i32 {
    let (a, b) = unsafe { (*(private as *const [u8; 32]), *(phone_public as *const [u8; 32])) };
    let Ok(s) = UdpSocket::bind(("127.0.0.1", port)) else { return -1 };
    std::thread::spawn(move || serve(s, a, b));
    0
}

/// Public key for a private key, for writing the WireGuard settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_public_key(private: *const u8, out: *mut u8) {
    let k = PublicKey::from(&StaticSecret::from(unsafe { *(private as *const [u8; 32]) }));
    unsafe { std::ptr::copy_nonoverlapping(k.as_bytes().as_ptr(), out, 32) }
}

static LINK: std::sync::Mutex<Option<(tokio::runtime::Runtime, core::Phone)>> = std::sync::Mutex::new(None);

/// Run one core command on this phone through the tunnel. Returns "ok" or what went wrong.
pub fn run(record: &str, command: &str) -> String {
    let mut link = LINK.lock().unwrap_or_else(|p| p.into_inner());
    for fresh in [false, true] {
        if link.is_none() {
            let go = || -> Result<_, Box<dyn std::error::Error + Send + Sync>> {
                let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
                let p = rt.block_on(core::Phone::connect(PEER.into(), 49152, &std::fs::read(record)?))?;
                Ok((rt, p))
            };
            match go() { Ok(l) => *link = Some(l), Err(e) => return format!("connect: {e}") }
        }
        let (rt, p) = link.as_mut().unwrap();
        match rt.block_on(async { tokio::time::timeout(Duration::from_secs(12), p.run(command)).await.unwrap_or(Err("took too long".into())) }) {
            Ok(()) => return "ok".into(),
            Err(e) => {
                *link = None; // the next command reconnects
                if fresh || !(command.starts_with("shot") || command.starts_with("open") || command == "ping") { return e.to_string(); } // never repeat a tap that may have landed
            }
        }
    }
    unreachable!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_run(record: *const std::ffi::c_char, command: *const std::ffi::c_char, out: *mut u8, cap: usize) {
    let text = |p| unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into_owned();
    let r = std::panic::catch_unwind(|| run(&text(record), &text(command))).unwrap_or_else(|_| "the control core crashed".into());
    let n = r.len().min(cap - 1);
    unsafe { std::ptr::copy_nonoverlapping(r.as_ptr(), out, n); *out.add(n) = 0; }
}

type HostFn = extern "C" fn(i32, *const std::ffi::c_char, *const std::ffi::c_char) -> *mut std::ffi::c_char;
unsafe extern "C" { fn free(p: *mut std::ffi::c_void); }
struct App { docs: String, tmp: String, call: HostFn }
static APP: std::sync::OnceLock<App> = std::sync::OnceLock::new();
impl App {
    fn ask(&self, kind: i32, a: &str, b: &str) -> Option<String> {
        let c = |s: &str| std::ffi::CString::new(s.replace('\0', "")).unwrap();
        let p = (self.call)(kind, c(a).as_ptr(), c(b).as_ptr());
        if p.is_null() { return None; }
        let s = unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into_owned();
        unsafe { free(p.cast()) }; // strdup'd by the app
        Some(s)
    }
    fn picture(&self, n: &str) -> String { format!("{}/screen{n}.png", self.tmp) }
    fn apps(&self) -> std::collections::HashMap<String, String> { self.installed().into_iter().map(|(n, b)| (brain::key(&n), b)).collect() }
    fn installed(&self) -> std::collections::HashMap<String, String> { // name as shown on the phone -> bundle id
        std::fs::read(format!("{}/apps.json", self.docs)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
}
impl brain::Host for App {
    fn act(&self, c: &str) -> Result<(), String> {
        let c = c.strip_prefix("open ").and_then(|n| self.apps().get(&brain::key(n)).map(|b| format!("open {b}"))).unwrap_or(c.into()); // the phone's own AI gives names
        if let Some(n) = c.strip_prefix("open ").filter(|n| !n.contains('.')) { // it does not see the list of apps, so tell it what comes close
            let near = |a: &String| brain::key(n).get(..3).is_some_and(|k| brain::key(a).contains(k));
            return Err(format!("no app called {n} is installed. Similar: {}", self.installed().into_keys().filter(near).take(12).collect::<Vec<_>>().join(", ")));
        }
        let c = c.strip_prefix("shot ").map(|n| format!("shot {}", self.picture(n))).unwrap_or(c);
        match run(&format!("{}/pairing.plist", self.docs), &c).as_str() { "ok" => {}, e => return Err(e.into()) }
        let Some(b) = c.strip_prefix("open ") else { return Ok(()) };
        if !core::SLOW.lock().unwrap().iter().any(|s| s == b) { return Ok(()); }
        let name = self.installed().into_iter().find(|(_, i)| i == b).map(|(n, _)| n).ok_or("that app is not in the list")?;
        brain::search_open(self, &name)
    }
    fn words(&self, n: &str) -> Result<Vec<brain::Word>, String> {
        let mut w: Vec<brain::Word> = serde_json::from_str(&self.ask(0, &self.picture(n), "").ok_or("could not read the screen")?).map_err(|e| e.to_string())?;
        w.extend(switches::read(&self.picture(n), &w));
        w.sort_by(|a, b| a.2.total_cmp(&b.2)); // keep a switch beside its name
        Ok(w)
    }
    fn think(&self, n: &str, note: &str) -> Result<String, String> { // The laptop when it is connected, else the user's own AI key.
        if let Some(r) = self.ask(1, &self.picture(n), note).filter(|r| !r.trim().is_empty()) { return Ok(r); }
        let services = ai::services(&std::fs::read_to_string(format!("{}/ai.txt", self.docs)).unwrap_or_default());
        if services.is_empty() { return Err("no AI".into()); }
        let mut names: Vec<_> = self.apps().into_keys().collect(); names.sort();
        let words = brain::Host::words(self, n)?;
        let r = ai::think(&services, &names, note, &words, || self.ask(5, &self.picture(n), ""), |url_key, body| self.ask(4, url_key, body));
        // The last request's steps, kept on the phone for finding faults.
        let log = format!("{}/steps.txt", self.docs);
        let old = if note.starts_with("User says:") { String::new() } else { std::fs::read_to_string(&log).unwrap_or_default() };
        let seen: Vec<_> = words.iter().take(14).map(|w| w.0.as_str()).collect();
        let _ = std::fs::write(&log, format!("{old}{note}\n  saw: {}\n  did: {r:?}\n", seen.join(" | ")));
        r
    }
    fn choose(&self, want: &str, rows: &[String]) -> Result<Vec<usize>, String> {
        let services = ai::services(&brain::Host::load(self, "ai.txt")); if services.is_empty() { return Err("no AI".into()); }
        let r = ai::choose(&services, want, rows, |url_key, body| self.ask(4, url_key, body));
        let log = format!("{}/steps.txt", self.docs);
        let _ = std::fs::write(&log, format!("{}Choosing from {} rows. {want}\n  chose: {:?}\n", std::fs::read_to_string(&log).unwrap_or_default(), rows.len(), r.as_ref().map(|v| v.iter().map(|i| rows[*i].as_str()).collect::<Vec<_>>())));
        r
    }
    fn load(&self, file: &str) -> String { std::fs::read_to_string(format!("{}/{file}", self.docs)).unwrap_or_default() }
    fn save(&self, file: &str, text: &str) { let _ = std::fs::write(format!("{}/{file}", self.docs), text); }
    fn tell(&self, m: serde_json::Value) { self.ask(2, &m.to_string(), ""); }
    fn answer(&self) -> String { self.ask(3, "", "").unwrap_or_default() }
}
fn guarded(p: *const std::ffi::c_char, f: impl Fn(&App, &str)) {
    let t = unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into_owned();
    let Some(a) = APP.get() else { return };
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(a, &t))).is_err() { brain::Host::tell(a, serde_json::json!({"say": "Something crashed, so I stopped.", "done": 1})); }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_host(docs: *const std::ffi::c_char, tmp: *const std::ffi::c_char, call: HostFn) {
    let t = |p| unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into_owned();
    let _ = APP.set(App { docs: t(docs), tmp: t(tmp), call });
}
/// 1 when this phone can reach its own controls.
#[unsafe(no_mangle)]
pub extern "C" fn pc_ready() -> i32 { APP.get().is_some_and(|a| brain::Host::act(a, "ping").is_ok()) as i32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_partial(text: *const std::ffi::c_char) { guarded(text, |a, t| brain::partial(a, t, &a.apps())) }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_command(text: *const std::ffi::c_char) { guarded(text, |a, t| brain::command(a, t, &a.apps())) }
/// 1 for a command that needs no AI.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_simple(text: *const std::ffi::c_char) -> i32 { let t = unsafe { std::ffi::CStr::from_ptr(text) }.to_string_lossy(); APP.get().is_some_and(|a| brain::simple(&t, &a.apps())) as i32 }
#[unsafe(no_mangle)]
pub extern "C" fn pc_stop() { brain::STOP.store(true, std::sync::atomic::Ordering::SeqCst) }

/// Try the phone's developer ports through the tunnel; writes a short report into `out`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_probe(out: *mut u8, cap: usize) {
    let mut s = String::new();
    for port in [49152u16, 62078, 58783] {
        let t = std::time::Instant::now();
        let r = std::net::TcpStream::connect_timeout(&(PEER, port).into(), Duration::from_secs(3));
        s += &format!("{port}: {} ({} ms)  ", r.map(|_| "open".into()).unwrap_or_else(|e| e.to_string()), t.elapsed().as_millis());
    }
    let n = s.len().min(cap - 1);
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), out, n); *out.add(n) = 0; }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn packet(dst: [u8; 4], n: usize) -> Vec<u8> {
        let mut p = vec![7u8; 20 + n];
        p[0] = 0x45; p[2..4].copy_from_slice(&((20 + n) as u16).to_be_bytes()); p[12..16].copy_from_slice(&PHONE); p[16..20].copy_from_slice(&dst); p
    }
    #[test]
    fn packets_come_back_through_a_real_tunnel() {
        let (a, b) = ([3u8; 32], [5u8; 32]);
        let pk = |k| *PublicKey::from(&StaticSecret::from(k)).as_bytes();
        let s = UdpSocket::bind("127.0.0.1:0").unwrap(); let at = s.local_addr().unwrap();
        let (pa, pb) = (pk(a), pk(b));
        std::thread::spawn(move || serve(s, a, pb));
        let c = UdpSocket::bind("127.0.0.1:0").unwrap(); c.connect(at).unwrap(); c.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut t = Tunn::new(StaticSecret::from(b), PublicKey::from(pa), None, None, 2, None);
        let (mut i, mut o) = (vec![0; 65536], vec![0; 65536]);
        let mut round = |p: &[u8]| -> Option<Vec<u8>> {
            if let TunnResult::WriteToNetwork(x) = t.encapsulate(p, &mut o) { c.send(x).unwrap(); }
            loop {
                let n = c.recv(&mut i).ok()?; let mut next: &[u8] = &i[..n];
                loop { match t.decapsulate(None, next, &mut o) {
                    TunnResult::WriteToNetwork(x) => { c.send(x).unwrap(); next = &[]; }
                    TunnResult::WriteToTunnelV4(x, _) => return Some(x.to_vec()),
                    _ => break } }
            }
        };
        for n in [40, 1300] {
            let p = packet(PEER, n); let r = round(&p).expect("no answer");
            assert_eq!((&r[12..16], &r[16..20], &r[20..]), (&PEER[..], &PHONE[..], &p[20..]));
        }
        assert!(round(&packet([8, 8, 8, 8], 40)).is_none(), "other addresses must be dropped");
        let t0 = std::time::Instant::now(); for _ in 0..2000 { round(&packet(PEER, 1300)).unwrap(); }
        println!("round trip {:.3} ms", t0.elapsed().as_secs_f64() / 2.0);
    }
}
