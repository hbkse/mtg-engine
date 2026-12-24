//! Reprints.

use mtg_engine::cards::ids::*;
use mtg_engine::*;

const P0: PlayerId = PlayerId(0);

fn printing(set: &str, number: &str) -> Printing {
    Printing {
        set: set.to_string(),
        collector_number: number.to_string(),
    }
}

#[test]
fn a_reprinted_card_has_one_definition_and_several_printings() {
    // Llanowar Elves: Alpha #210 and Foundations #227, among its other
    // printings in the fetched sets.
    let printings = cards::printings_of(&LLANOWAR_ELVES);
    assert!(printings.len() > 2, "{printings:?}");
    assert!(printings.contains(&printing("fdn", "227")));
    assert!(printings.contains(&printing("lea", "210")));
    let alpha: Vec<OracleId> = cards::set_list("lea")
        .into_iter()
        .map(|(_, id)| id)
        .collect();
    assert!(alpha.contains(&LLANOWAR_ELVES) && alpha.contains(&LIGHTNING_BOLT));

    let registered = cards::card(&LLANOWAR_ELVES).unwrap();
    assert_eq!(registered.printing, None, "the registry holds no printing");
    let alpha_elves = cards::card_printed("lea", "210").unwrap();
    assert_eq!(alpha_elves.printing, Some(printing("lea", "210")));
    assert_eq!(
        CardDefinition {
            printing: None,
            ..alpha_elves
        },
        registered,
        "same rules definition"
    );
    assert!(cards::card_printed("lea", "999").is_none());
}

#[test]
fn a_scenario_can_take_its_printings_from_a_set() {
    let s = Scenario::new()
        .printings_from("lea")
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert_eq!(
        s.object(elves).unwrap().card.printing,
        Some(printing("lea", "210"))
    );
    assert_eq!(
        s.object(bolt).unwrap().card.printing,
        Some(printing("lea", "161"))
    );
    assert_eq!(s.object(bear).unwrap().card.printing, None, "not in Alpha");

    // The printing survives a zone change (the card is the same card) and
    // the JSON round trip; without one, nothing is serialized.
    let json = serde_json::to_string(&s).unwrap();
    assert!(json.contains(r#""printing":{"set":"lea","collector_number":"210"}"#));
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    let plain = serde_json::to_string(&cards::card(&BEAR_CUB).unwrap()).unwrap();
    assert!(!plain.contains("printing"));
}

#[test]
fn printings_never_change_how_a_card_plays() {
    // Tap the Alpha Elves for mana exactly like the registry's.
    let s = Scenario::new()
        .permanent(P0, cards::card_printed("lea", "210").unwrap())
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[FOREST])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::tap(&[elves, forest]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}
