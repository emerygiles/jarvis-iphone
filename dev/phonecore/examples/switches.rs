//! switches PICTURE.png [WORDS.json]: print the switches and ticks found
fn main() { let a: Vec<String> = std::env::args().collect();
    let rows: Vec<phonecore::brain::Word> = match a.get(2) { Some(f) => serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap(), None => (10..190).map(|i| (format!("y{:.1}", i as f64 / 2.0), 0.1, i as f64 / 200.0)).collect() };
    println!("{} {:?}", a[1], phonecore::switches::read(&a[1], &rows).iter().map(|w| w.0.clone()).collect::<Vec<_>>());
}
