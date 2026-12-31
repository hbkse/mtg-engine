//! Behaviour tests for the colorless Betrayers of Kamigawa (BOK) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

/// Umezawa's Jitte: counters for any combat damage; the mode is chosen as
/// it's activated.
#[test]
fn umezawas_jitte_counts_and_spends() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &UMEZAWAS_JITTE, P0, &HILL_GIANT)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let jitte = on(&s, P0, &UMEZAWAS_JITTE);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let charge = CounterKind::Named("charge".into());
    let s = resolve_stack(&hit_unblocked(&s, giant));
    assert_eq!(s.object(jitte).unwrap().counter(&charge), 2);
    let i = ability_index(&s, jitte, "Remove a charge counter");
    let mode = |m, targets: Vec<Target>| {
        let action = GameAction::activate(P0, jitte, i).targets(targets).mode(m);
        resolve_top(&act(&s, action.build()))
    };
    let pumped = mode(0, vec![]);
    assert_eq!(
        (pumped.power(giant), pumped.toughness(giant)),
        (Some(5), Some(5))
    );
    assert_eq!(pumped.object(jitte).unwrap().counter(&charge), 1);
    assert_eq!(mode(1, vec![Target::Object(bears)]).power(bears), Some(1));
    assert_eq!(mode(2, vec![]).player(P0).life, 22);
}

/// Slumbering Tora is as big as the mana value of the Spirit or Arcane card
/// discarded for it, until end of turn; no other card pays.
#[test]
fn slumbering_tora_is_as_big_as_the_discarded_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SLUMBERING_TORA])
        .hand(P0, &[KODAMA_OF_THE_CENTER_TREE, SHIVAN_DRAGON])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tora = s.find_on_battlefield(P0, &SLUMBERING_TORA).unwrap();
    let with = |card: &OracleId| {
        let pay = Payment {
            additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
            ..Payment::from_pool()
        };
        activate(&s, P0, tora, 0, vec![], pay)
    };
    assert!(with(&SHIVAN_DRAGON).is_err());
    let s = resolve_top(&with(&KODAMA_OF_THE_CENTER_TREE).unwrap());
    assert_eq!((s.power(tora), s.toughness(tora)), (Some(5), Some(5)));
}
