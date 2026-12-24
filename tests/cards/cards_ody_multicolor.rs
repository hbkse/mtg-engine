//! Behaviour tests for the multicolour Odyssey (ODY) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Atogatog: an Atog's power, read as it was sacrificed.
#[test]
fn atogatog_eats_atogs() {
    let s = Scenario::new()
        .battlefield(P0, &[ATOGATOG, PSYCHATOG, GRIZZLY_BEARS])
        .counters(P0, &PSYCHATOG, CounterKind::PlusOnePlusOne, 2)
        .build();
    let it = s.find_on_battlefield(P0, &ATOGATOG).unwrap();
    let eat = |c: &OracleId| {
        let paid = Payment {
            additional: vec![AdditionalCost::Sacrifice(
                s.find_on_battlefield(P0, c).unwrap(),
            )],
            ..Payment::default()
        };
        activate(&s, P0, it, 0, vec![], paid)
    };
    assert!(eat(&GRIZZLY_BEARS).is_err());
    assert_eq!(resolve_top(&eat(&PSYCHATOG).unwrap()).power(it), Some(8));
}

/// Decimate needs all four, but one permanent may fill two (its ruling).
#[test]
fn decimate_may_name_an_artifact_creature_twice() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, COMPULSION, FOREST])
        .hand(P0, &[DECIMATE])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let at = |c: &OracleId| obj(s.find_on_battlefield(P1, c).unwrap());
    let bird = at(&ORNITHOPTER);
    let targets = vec![bird, bird, at(&COMPULSION), at(&FOREST)];
    let s = cast(&s, P0, &DECIMATE, targets, Payment::from_pool());
    assert_eq!(resolve_top(&s).player(P1).graveyard.len(), 3);
}

/// Vampiric Dragon grows for creatures it damaged this turn.
#[test]
fn vampiric_dragon_grows_for_its_kills() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRIC_DRAGON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let dragon = s.find_on_battlefield(P0, &VAMPIRIC_DRAGON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, dragon, "1 damage to target creature");
    let s = activate(&s, P0, dragon, i, vec![obj(bears)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    assert_eq!(resolve_stack(&s).power(dragon), Some(6));
}
