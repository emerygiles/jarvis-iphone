//! Pair the phone with Hey Phone: advertise it, show the code, save the record. usage: pair OUT.plist
use idevice::remote_pairing::{PAIRABLE_HOST_SERVICE_TYPE, PairableHost, PairableHostInfo, RpPairingFile, RpPairingSocket};
use mdns_sd::{ServiceDaemon, ServiceInfo};
#[tokio::main]
async fn main() {
    let out = std::env::args().nth(1).expect("where to save");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut file = RpPairingFile::generate("Hey Phone");
    let info = PairableHostInfo::generate("Hey Phone", "Mac17,7");
    let id = file.identifier.clone();
    let txt = info.mdns_txt_records(&id);
    let props: Vec<(&str, &str)> = txt.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let mdns = ServiceDaemon::new().unwrap();
    mdns.set_service_name_len_max(30).unwrap();
    mdns.register(ServiceInfo::new(PAIRABLE_HOST_SERVICE_TYPE, &id, &format!("heyphone-{}.local.", &id[..8]), "", port, &props[..]).unwrap().enable_addr_auto()).unwrap();
    println!("READY");
    let irk = info.alt_irk.to_vec();
    let (stream, _) = listener.accept().await.unwrap();
    let mut host = PairableHost::new(RpPairingSocket::new_device(stream), info);
    let who = host.accept_fallible(&mut file, |pin| async move { println!("CODE {pin}"); Ok(()) }, |_, _| async { Ok(()) }).await.expect("pairing failed");
    let mut d = plist::Dictionary::new();
    file.alt_irk = Some(irk);
    d.insert("mine".into(), plist::Value::Data(file.to_bytes()));
    d.insert("host".into(), id.into());
    for (k, v) in [("account", &who.peer.account_id), ("model", &who.peer.model), ("name", &who.peer.name), ("udid", &who.peer.remotepairing_udid), ("pairing_id", &who.pairing_identifier)] { d.insert(k.into(), v.clone().into()); }
    d.insert("irk".into(), plist::Value::Data(who.peer.alt_irk.clone()));
    d.insert("key".into(), plist::Value::Data(who.long_term_public_key.to_vec()));
    plist::Value::Dictionary(d).to_file_binary(&out).unwrap();
    println!("PAIRED");
}
