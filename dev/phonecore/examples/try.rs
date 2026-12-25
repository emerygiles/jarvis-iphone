//! Drive a phone from the laptop with the same core the app uses.
//! usage: try IP PORT RECORD "tap .5 .5" "drag .5 .7 .5 .3 .25" "key 5 1" "open BUNDLE" "wait .8" "shot FILE"
use phonecore::core::Phone;
use std::time::Instant;
#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Instant::now();
    let mut p = Phone::connect(a[1].parse().unwrap(), a[2].parse().unwrap(), &std::fs::read(&a[3]).unwrap()).await.unwrap();
    println!("connected {:.2}s", t.elapsed().as_secs_f64());
    for c in &a[4..] {
        let t = Instant::now();
        println!("{c}: {:?} {:.2}s", p.run(c).await, t.elapsed().as_secs_f64());
    }
}
