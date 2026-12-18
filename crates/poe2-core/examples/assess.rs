//! `cargo run --example assess -- path/to/item.txt` prints parse + value JSON.
use poe2_core::{parse_item, ItemValueEngine};

fn main() {
    let path = std::env::args().nth(1).expect("usage: assess <item.txt>");
    let text = std::fs::read_to_string(&path).expect("read item text");
    match parse_item(&text) {
        Ok(item) => {
            let result = ItemValueEngine::default().assess(&item);
            println!("{}", serde_json::to_string_pretty(&item).unwrap());
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }
        Err(e) => eprintln!("parse error: {e}"),
    }
}
