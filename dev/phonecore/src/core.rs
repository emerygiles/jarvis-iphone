//! See and control the phone through its own developer services.
use idevice::core_device::{AppServiceClient, ButtonState, DigitizerEdge, DigitizerEventType, DigitizerTarget, ImageFormat, IndigoHidClient, ScreenCaptureServiceClient};
use idevice::remote_pairing::{PeerDevice, RemotePairingClient, RpPairingFile, RpPairingSocket, VerifiedPeerIdentity, connect_tls_psk_tunnel_native};
use idevice::{ReadWrite, RsdService, rsd::RsdHandshake, tcp::adapter::Adapter};
use std::{error::Error, net::IpAddr, time::Duration};
use tokio::{net::TcpStream, time::{sleep, timeout}};

type Res<T> = Result<T, Box<dyn Error + Send + Sync>>;
type Any = Box<dyn ReadWrite>;
fn e(x: impl std::fmt::Debug) -> Box<dyn Error + Send + Sync> { format!("{x:?}").into() }

/// Apps such as YouTube that take 12 s to answer a launch. The caller opens these through the phone's Search instead.
pub static SLOW: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub struct Phone {
    _pairing: RemotePairingClient<RpPairingSocket<TcpStream>>, // the tunnel closes when this does
    net: idevice::tcp::handle::AdapterHandle,
    services: RsdHandshake,
    shot: ScreenCaptureServiceClient<Any>,
    hid: IndigoHidClient<Any>,
    apps: Option<AppServiceClient<Any>>,
}

impl Phone {
    pub async fn connect(ip: IpAddr, port: u16, record: &[u8]) -> Res<Phone> {
        timeout(Duration::from_secs(20), Self::open(ip, port, record)).await.map_err(|_| e("connecting took too long"))?
    }

    async fn open(ip: IpAddr, port: u16, record: &[u8]) -> Res<Phone> {
        let r: plist::Dictionary = plist::from_bytes(record)?;
        let s = |k: &str| r.get(k).and_then(|v| v.as_string()).map(str::to_owned).ok_or_else(|| e(format!("pairing record lacks {k}")));
        let b = |k: &str| r.get(k).and_then(|v| v.as_data()).map(<[u8]>::to_vec).ok_or_else(|| e(format!("pairing record lacks {k}")));
        let who = VerifiedPeerIdentity {
            peer: PeerDevice { account_id: s("account")?, alt_irk: b("irk")?, model: s("model")?, name: s("name")?, remotepairing_udid: s("udid")? },
            pairing_identifier: s("pairing_id")?,
            long_term_public_key: b("key")?.try_into().map_err(e)?,
        };
        let mut mine = RpPairingFile::from_bytes(&b("mine")?).map_err(e)?;
        mine.alt_irk = Some(who.peer.alt_irk.clone());
        let mut pairing = RemotePairingClient::new(RpPairingSocket::new(timeout(Duration::from_secs(4), TcpStream::connect((ip, port))).await.map_err(|_| e("no answer; is the WireGuard tunnel on?"))??), &s("host")?);
        pairing.connect_paired(&mut mine, &who).await.map_err(e)?;
        let port = pairing.create_tcp_listener().await.map_err(e)?;
        let stream = TcpStream::connect((ip, port)).await?;
        stream.set_nodelay(true)?;
        let t = connect_tls_psk_tunnel_native(stream, pairing.encryption_key()).await.map_err(e)?;
        let (me, them, mtu, rsd) = (t.info.client_address.parse()?, t.info.server_address.parse()?, t.info.mtu as usize, t.info.server_rsd_port);
        let mut a = Adapter::new(Box::new(t.into_inner()), me, them);
        a.set_mss(mtu.saturating_sub(100).max(1200));
        let mut net = a.to_async_handle();
        let mut services = RsdHandshake::new(net.connect(rsd).await?).await.map_err(e)?;
        Ok(Phone {
            shot: ScreenCaptureServiceClient::connect_rsd(&mut net, &mut services).await.map_err(e)?,
            hid: IndigoHidClient::connect_rsd(&mut net, &mut services).await.map_err(e)?,
            apps: Some(AppServiceClient::connect_rsd(&mut net, &mut services).await.map_err(e)?),
            _pairing: pairing, net, services,
        })
    }

    pub async fn shot(&mut self) -> Res<Vec<u8>> {
        timeout(Duration::from_secs(8), self.shot.take_screenshot(None, ImageFormat::Png)).await.map_err(|_| e("the screenshot took too long"))?.map_err(e)
    }

    async fn finger(&mut self, x: f64, y: f64, k: DigitizerEventType) -> Res<()> {
        self.hid.send_digitizer((x, y), None, k, DigitizerEdge::None, DigitizerTarget::MainScreen).await.map_err(e)
    }

    pub async fn tap(&mut self, x: f64, y: f64) -> Res<()> {
        self.finger(x, y, DigitizerEventType::Start).await?;
        sleep(Duration::from_millis(50)).await;
        self.finger(x, y, DigitizerEventType::End).await
    }

    pub async fn drag(&mut self, a: (f64, f64), b: (f64, f64), secs: f64, hold: bool) -> Res<()> {
        for i in 0..=20 {
            let t = i as f64 / 20.0; let t = if hold { 1.0 - (1.0 - t).powi(3) } else { t }; // a scroll slows to a stop, or the list glides on and swallows the next tap
            if i > 0 { sleep(Duration::from_secs_f64(secs.clamp(0.05, 3.0) / 20.0)).await; }
            self.finger(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, if i == 0 { DigitizerEventType::Start } else { DigitizerEventType::Position }).await?;
        }
        for _ in 0..if hold { 8 } else { 0 } { sleep(Duration::from_millis(15)).await; self.finger(b.0, b.1, DigitizerEventType::Position).await?; } // resting first stops the list from flying on
        self.finger(b.0, b.1, DigitizerEventType::End).await
    }

    async fn button(&mut self, usage: u64) -> Res<()> {
        self.hid.send_button(12, usage, ButtonState::Down).await.map_err(e)?;
        sleep(Duration::from_millis(50)).await;
        self.hid.send_button(12, usage, ButtonState::Up).await.map_err(e)
    }

    /// Press one keyboard key by its HID usage, holding shift (1) or command (2).
    pub async fn key(&mut self, usage: u64, held: u64) -> Res<()> {
        let gap = Duration::from_millis(12);
        let with = [0, 0xE1, 0xE3][held.min(2) as usize];
        if with > 0 { self.hid.send_button(7, with, ButtonState::Down).await.map_err(e)?; }
        self.hid.send_button(7, usage, ButtonState::Down).await.map_err(e)?;
        sleep(gap).await;
        self.hid.send_button(7, usage, ButtonState::Up).await.map_err(e)?;
        if with > 0 { self.hid.send_button(7, with, ButtonState::Up).await.map_err(e)?; }
        sleep(gap).await;
        Ok(())
    }

    pub async fn open_app(&mut self, bundle: &str) -> Res<()> {
        if SLOW.lock().unwrap().iter().any(|b| b == bundle) { return Ok(()); }
        let mut apps = match self.apps.take() { Some(a) => a, None => AppServiceClient::connect_rsd(&mut self.net, &mut self.services).await.map_err(e)? };
        // When slow, drop this client: its late answer would be taken for the next one's.
        let done = timeout(Duration::from_millis(700), apps.launch_application(bundle, &[], bundle == "com.apple.Preferences", false, None, None, None)).await;
        match done { Ok(r) => { self.apps = Some(apps); r.map(|_| ()).map_err(e) } Err(_) => { SLOW.lock().unwrap().push(bundle.into()); Ok(()) } }
    }

    /// Show a web link in Safari.
    async fn url(&mut self, link: &str) -> Res<()> {
        let mut apps = match self.apps.take() { Some(a) => a, None => AppServiceClient::connect_rsd(&mut self.net, &mut self.services).await.map_err(e)? };
        let with = plist::Dictionary::from_iter([("payloadURL", plist::Value::from(link))]);
        let r = apps.launch_application("com.apple.mobilesafari", &[], false, false, None, Some(with), None).await;
        self.apps = Some(apps); r.map(|_| ()).map_err(e)
    }

    /// One text command, so the app and the laptop test drive the same code.
    pub async fn run(&mut self, command: &str) -> Res<()> {
        let (name, rest) = command.split_once(' ').unwrap_or((command, ""));
        let n: Vec<f64> = rest.split(' ').filter_map(|x| x.parse().ok()).collect();
        match (name, n.as_slice()) {
            ("tap", &[x, y]) => self.tap(x, y).await,
            ("drag" | "scroll", &[a, b, c, d, t]) => self.drag((a, b), (c, d), t, name == "scroll").await,
            ("key", &[k, s]) => self.key(k as u64, s as u64).await,
            ("ping", _) => Ok(()),
            ("home", _) => { // the Home button's signal; a swipe from the bottom edge is not always seen as Home
                self.button(0x40).await
            }
            ("search", _) => self.button(0x221).await, // the Search key
            ("back", _) => { // swipe in from the left edge
                for i in 0..=12 {
                    let k = match i { 0 => DigitizerEventType::Start, 12 => DigitizerEventType::End, _ => DigitizerEventType::Position };
                    self.hid.send_digitizer((0.002 + 0.06 * i as f64, 0.5), None, k, DigitizerEdge::Left, DigitizerTarget::MainScreen).await.map_err(e)?;
                    sleep(Duration::from_millis(12)).await;
                }
                Ok(())
            }
            ("wait", &[t]) => { sleep(Duration::from_secs_f64(t.clamp(0.0, 10.0))).await; Ok(()) }
            ("url", _) => self.url(rest).await,
            ("open", _) => self.open_app(rest).await,
            ("shot", _) => { let png = self.shot().await?; Ok(std::fs::write(rest, png)?) }
            _ => Err(e(format!("unknown command {command}"))),
        }
    }
}
