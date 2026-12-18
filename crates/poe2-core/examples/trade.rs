//! `cargo run --example trade -- item.txt` prints the trade checklist text.
use poe2_core::trade::{build_checklist, DEFAULT_MARGIN};
use poe2_core::{parse_item, ItemValueEngine};

fn main() {
    let path = std::env::args().nth(1).expect("usage: trade <item.txt>");
    let item = parse_item(&std::fs::read_to_string(path).expect("read item")).expect("parse");
    let engine = ItemValueEngine::default();
    let value = engine.assess(&item);
    print!(
        "{}",
        build_checklist(&item, &value, &engine.catalog, DEFAULT_MARGIN).to_text()
    );
}
