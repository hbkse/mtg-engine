//! The card registry: the compiled card store found through the generated
//! index, and card definitions registered at runtime (as the wasm build,
//! which compiles no cards, loads them from exported data).

use mtg_engine::cards::ids::*;
use mtg_engine::*;
use std::collections::BTreeMap;

const P0: PlayerId = PlayerId(0);

/// Every compiled card is found by oracle id through the index `build.rs`
/// generates from the card store, exactly once, and by name through the
/// name table it generates from the data: the index can't drift from the
/// definitions. Every card the manifests call implemented is compiled, and
/// every compiled card is implemented in each set that prints it.
#[test]
fn every_compiled_card_is_found_through_the_generated_index() {
    let mut seen: BTreeMap<OracleId, String> = BTreeMap::new();
    for def in cards::compiled_cards() {
        let id = def.oracle_id.clone().unwrap();
        if let Some(other) = seen.insert(id.clone(), def.name.clone()) {
            panic!("{} is defined twice (also as {other})", def.name);
        }
        assert_eq!(
            cards::card(&id).as_ref(),
            Some(&def),
            "{} isn't found through the index",
            def.name
        );
        assert_eq!(
            cards::card_named(&def.name).as_ref(),
            Some(&def),
            "{} isn't found by name",
            def.name
        );
    }
    for set in cards::sets() {
        for entry in set.entries {
            assert_eq!(
                entry.status == cards::Status::Implemented,
                seen.contains_key(&entry.card),
                "{} #{}: status {:?}",
                set.code,
                entry.number,
                entry.status
            );
        }
    }
}

/// What `export_cards` writes and the wasm build embeds: every compiled
/// definition survives a JSON round trip unchanged.
#[test]
fn compiled_definitions_round_trip_through_json() {
    for def in cards::compiled_cards() {
        let json = serde_json::to_string(&def).unwrap();
        let back: CardDefinition = serde_json::from_str(&json).unwrap();
        assert!(back == def, "{} changes through JSON", def.name);
    }
}

/// A card definition registered at runtime (here under an oracle id no
/// compiled card has) is found by lookups, decks and `Scenario`, and plays.
#[test]
fn a_registered_card_plays() {
    let id = OracleId::new("00000000-0000-4000-8000-00000000beef");
    let mut bear = cards::card(&BEAR_CUB).unwrap();
    bear.oracle_id = Some(id.clone());
    bear.name = "Registered Test Bear".into();
    // As loaded from exported JSON.
    let json = serde_json::to_string(&vec![bear.clone()]).unwrap();
    let loaded: Vec<CardDefinition> = serde_json::from_str(&json).unwrap();
    assert_eq!(cards::register(loaded), Ok(1));

    assert_eq!(cards::card(&id), Some(bear.clone()));
    assert_eq!(
        cards::card_named("Registered Test Bear"),
        Some(bear.clone())
    );
    assert_eq!(
        cards::card_name("registered test bear").as_deref(),
        Some("Registered Test Bear")
    );
    assert!(cards::implemented().iter().any(|(i, _)| *i == id));
    assert_eq!(cards::deck(std::slice::from_ref(&id)), Ok(vec![bear]));

    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&id))
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.players[0].hand[0];
    let s = apply(&s, GameAction::cast(P0, card).build(), &ApplyFlags::NONE)
        .expect("the registered card casts");
    assert_eq!(s.stack.len(), 1);
}

/// Registration refuses a card without an oracle id, a blocked card or an
/// excluded card, and then registers nothing.
#[test]
fn registration_refuses_cards_without_identity_or_blocked() {
    let token = CardDefinition::creature_token("Spirit", &[], &["Spirit"], 1, 1);
    let unnamed = OracleId::new("00000000-0000-4000-8000-00000000cafe");
    let mut fine = cards::card(&BEAR_CUB).unwrap();
    fine.oracle_id = Some(unnamed.clone());
    assert!(cards::register(vec![fine.clone(), token]).is_err());
    assert_eq!(cards::card(&unnamed), None, "nothing was registered");

    if let Some(b) = cards::blocked().next() {
        let mut blocked = fine.clone();
        blocked.oracle_id = Some(b.card.clone());
        assert!(cards::register(vec![blocked]).is_err());
        assert_eq!(cards::card(&b.card), None);
    }
    let e = cards::excluded().next().expect("an excluded card");
    let mut excluded = fine;
    excluded.oracle_id = Some(e.card.clone());
    assert!(cards::register(vec![excluded]).is_err());
    assert_eq!(cards::card(&e.card), None);
}
