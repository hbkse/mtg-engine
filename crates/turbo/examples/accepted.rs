//! Which cards of a set this engine plays, and why not the others.
//! `accepted <export dir> <set> [other card]...`, over what `export_cards`
//! wrote.
use mtg_engine_turbo::cards::Table;
use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let read = |p: String| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    };
    let set = read(format!("{}/sets/{}.json", args[1], args[2]));
    let mut table = Table::default();
    let (mut yes, mut why) = (Vec::new(), BTreeMap::<String, Vec<String>>::new());
    let index = read(format!("{}/index.json", args[1]));
    let others = index.as_object().unwrap().iter();
    let others = others.filter(|(_, name)| args[3..].iter().any(|x| *name == x));
    let ids = set["entries"].as_array().unwrap().iter();
    let ids = ids.map(|e| e[1].as_str().unwrap());
    for id in ids.chain(others.map(|(id, _)| &**id)) {
        let path = format!("{}/defs/{id}.json", args[1]);
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let def: mtg_engine_core::CardDefinition = serde_json::from_str(&text).unwrap();
        match table.add(&def) {
            Ok(_) => yes.push(def.name.to_string()),
            Err(e) => why.entry(e).or_default().push(def.name.to_string()),
        }
    }
    println!("{} played: {}", yes.len(), yes.join(", "));
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
    for (w, cards) in why {
        println!(
            "{:3} {w}: {}",
            cards.len(),
            cards[..cards.len().min(3)].join(", ")
        );
    }
}
