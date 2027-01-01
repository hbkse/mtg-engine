//! The numbers a set's cards, tokens and texts have, which a network trained
//! on them goes by: they have to stay the same when this engine learns to
//! play more. `numbers <export dir> <set> [other card's id]...`.
use mtg_engine_turbo::cards::Table;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let read = |p: String| std::fs::read_to_string(p).ok();
    let set = read(format!("{}/sets/{}.json", args[1], args[2])).unwrap();
    let set: serde_json::Value = serde_json::from_str(&set).unwrap();
    let ids = set["entries"].as_array().unwrap().iter();
    let ids = ids.map(|e| e[1].as_str().unwrap());
    let mut table = Table::default();
    for id in ids.chain(args[3..].iter().map(|x| &**x)) {
        let Some(text) = read(format!("{}/defs/{id}.json", args[1])) else {
            continue;
        };
        let def: mtg_engine_core::CardDefinition = serde_json::from_str(&text).unwrap();
        let yes = table.add(&def).is_ok();
        println!(
            "{} {yes}: cards to {}, texts to {}",
            def.name,
            table.cards.len(),
            table.texts.len()
        );
    }
    for (i, c) in table.cards.iter().enumerate() {
        let triggered: Vec<_> = c.triggered.iter().map(|t| &t.modes).collect();
        let activated: Vec<_> = c.activated.iter().map(|t| t.text).collect();
        println!("{i} {} {:?} {triggered:?} {activated:?}", c.name, c.modes);
    }
    println!("{:?}", table.subtype_names);
}
