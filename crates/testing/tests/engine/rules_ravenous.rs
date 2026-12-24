//! Ravenous (rule 702.156a).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn tyranid() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tyranid"),
        "Tyranid",
        "{X}{G}",
        &["Tyranid"],
        1,
        1,
    )
    .ravenous()
}

/// Rule 702.156a: it enters with X +1/+1 counters, and draws a card only if X
/// is 5 or more, however many counters it got or still has.
#[test]
fn ravenous_enters_with_x_counters_and_draws_from_five() {
    for (x, draws) in [(0, 0), (4, 0), (5, 1), (6, 1)] {
        let s = Scenario::new()
            .card_in_hand(P0, tyranid())
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Green, x + 1)
            .build();
        let g = resolve_top(&cast_x(
            &s,
            P0,
            &OracleId::new("test-tyranid"),
            vec![],
            x,
            Payment::default(),
        ));
        let id = g.find_on_battlefield_named(P0, "Tyranid").unwrap();
        assert_eq!(g.power(id), Some(1 + x as i32));
        assert_eq!(g.stack.len(), draws, "X = {x}");
        if draws > 0 {
            assert_eq!(resolve_top(&g).player(P0).hand.len(), draws);
        }
    }
}

/// Rule 107.3m: X is 0 for a permanent that wasn't a spell.
#[test]
fn a_ravenous_creature_put_onto_the_battlefield_has_x_zero() {
    let raise = CardDefinition::sorcery(OracleId::new("test-raise"), "Raise", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: Some(PlayerRef::Controller),
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, raise)
        .card_in_graveyard(P0, tyranid())
        .build();
    let card = s.player(P0).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-raise"),
        vec![Target::Object(card)],
        Payment::default(),
    ));
    let id = s.find_on_battlefield_named(P0, "Tyranid").unwrap();
    assert_eq!(s.power(id), Some(1));
    assert!(s.stack.is_empty());
}
