//! An engine built without the cards (no `every-card` feature): what it says
//! of the cards it lacks, and what it knows of those its client loads. One
//! test, as the cards loaded are the whole program's.

use super::*;
use catalog::Cards;

const EVERY_CARD: &str = include_str!(concat!(env!("OUT_DIR"), "/cards.txt"));

fn value(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

#[test]
fn an_engine_without_the_cards_plays_with_those_loaded_and_names_those_it_lacks() {
    start();
    let every = Cards::read(EVERY_CARD).unwrap();
    let id = |name: &str| every.id_named(name).unwrap().to_string();
    let file = |names: &[&str]| every.file_for(&names.iter().map(|n| id(n)).collect());
    let [bolt, bears] = ["Lightning Bolt", "Grizzly Bears"].map(id);
    let hand = |id: &str| {
        let zone = serde_json::json!({ "player": 0, "zone": "hand", "cards": [id] });
        value(&scenario(
            &serde_json::json!({ "zones": [zone] }).to_string(),
        ))
    };

    // None loaded: the card is named, not taken for one that doesn't exist.
    assert!(!has_every_card());
    assert_eq!(hand(&bolt)["needs_cards"], serde_json::json!([bolt]));
    assert_eq!(value(&card_index()), serde_json::json!({}));
    // The tokens are always there.
    assert!(value(&token_index()).as_object().unwrap().len() > 100);

    // One loaded: known as in any engine, and the others still aren't.
    let loaded = load_cards(file(&["Lightning Bolt"]).into());
    assert_eq!(value(&loaded), serde_json::json!({ "ok": true }));
    assert!(!has_every_card());
    let state = hand(&bolt);
    assert_eq!(state["objects"]["1"]["card"]["name"], "Lightning Bolt");
    assert_eq!(hand(&bears)["needs_cards"], serde_json::json!([bears]));
    let shown = value(&card_display());
    assert_eq!(shown["cards"].as_object().unwrap().len(), 1);
    assert!(
        shown["cards"][&bolt]["text"]
            .as_str()
            .unwrap()
            .contains("3 damage")
    );
    assert!(shown["tokens"].as_object().unwrap().len() > 100);
    let entries = value(&set_manifest("lea"))["entries"].clone();
    assert_eq!(entries.as_array().unwrap().len(), 1, "{entries}");
    assert_eq!(entries[0][1], bolt);
    // An answer that needed no other card is an answer.
    assert_eq!(value(&acting(&state.to_string()))["player"], 0);

    // Another beside it: both.
    load_cards(file(&["Grizzly Bears"]).into());
    assert_eq!(
        hand(&bears)["objects"]["1"]["card"]["name"],
        "Grizzly Bears"
    );
    assert_eq!(value(&card_index()).as_object().unwrap().len(), 2);
    assert_eq!(
        value(&set_manifest("lea"))["entries"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // A question about any card there is needs them all.
    assert_eq!(cards::card_name("Hill Giant"), None);
    assert_eq!(value(&json(&()))["needs_cards"], serde_json::json!(["*"]));
    assert!(!cards::is_nonlegendary_creature_name("Hill Giant"));
    assert_eq!(value(&json(&()))["needs_cards"], serde_json::json!(["*"]));
    let made = value(&card_file(&state.to_string(), "[]"));
    assert_eq!(made["error"], "only some cards are loaded");

    // Not a card file.
    assert!(value(&load_cards(b"no header".to_vec()))["error"].is_string());

    // Every card.
    load_cards(EVERY_CARD.into());
    assert!(has_every_card());
    assert_eq!(
        cards::card_name("hill giant").as_deref(),
        Some("Hill Giant")
    );
    assert!(cards::is_nonlegendary_creature_name("Hill Giant"));
    assert_eq!(value(&json(&true)), true);
}
