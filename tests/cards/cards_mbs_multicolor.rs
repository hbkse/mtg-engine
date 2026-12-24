//! Behaviour tests for the multicolor Mirrodin Besieged (MBS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Glissa, the Traitor: "First strike, deathtouch. Whenever a creature an
/// opponent controls dies, you may return target artifact card from your
/// graveyard to your hand."
#[test]
fn glissa_the_traitor_recovers_artifacts_when_opposing_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[GLISSA_THE_TRAITOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let glissa = s.find_on_battlefield(P0, &GLISSA_THE_TRAITOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(s.has_keyword(glissa, Keyword::FirstStrike));
    assert!(s.has_keyword(glissa, Keyword::Deathtouch));
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = choose_targets(&c, P0, vec![Target::Object(ring)]);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert!(yes.find_in_hand(P0, &SOL_RING).is_some());
    let no = option(&c, P0, 0);
    assert!(no.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// Tezzeret, Agent of Bolas: +1 looks at the top five for an artifact card.
#[test]
fn tezzeret_plus_one_finds_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_AGENT_OF_BOLAS])
        .library(P0, &[ISLAND, FOREST, SOL_RING, ISLAND, FOREST, ISLAND])
        .build();
    let tez = s.find_on_battlefield(P0, &TEZZERET_AGENT_OF_BOLAS).unwrap();
    let i = ability_index(&s, tez, "Look at the top five");
    let c = resolve_top(&activate(&s, P0, tez, i, vec![], Payment::default()).unwrap());
    let ring = find_in_library(&c, P0, &SOL_RING).unwrap();
    let c = choose(&c, P0, vec![ring]);
    let c = match c.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&c, P0, cards),
        _ => c,
    };
    assert!(c.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(c.player(P0).library.len(), 5);
}

/// Tezzeret's -1: "Target artifact becomes an artifact creature with base
/// power and toughness 5/5." Ruling: it keeps its types; later modifiers apply.
#[test]
fn tezzeret_minus_one_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_AGENT_OF_BOLAS, SOL_RING])
        .build();
    let tez = s.find_on_battlefield(P0, &TEZZERET_AGENT_OF_BOLAS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, tez, "Target artifact becomes");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            tez,
            i,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((c.power(ring), c.toughness(ring)), (Some(5), Some(5)));
    let t = c.characteristics(ring).unwrap();
    assert!(t.types.contains(&CardType::Artifact) && t.types.contains(&CardType::Creature));
    // Indefinite: still a creature after the turn's end.
    let later = settle(&advance_until(&c, |s| s.turn.step == Step::End));
    assert_eq!(later.power(ring), Some(5));
}

/// Tezzeret's -4: "Target player loses X life and you gain X life, where X is
/// twice the number of artifacts you control."
#[test]
fn tezzeret_minus_four_drains_twice_the_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_AGENT_OF_BOLAS, SOL_RING, SOL_RING])
        .counters(P0, &TEZZERET_AGENT_OF_BOLAS, CounterKind::Loyalty, 2)
        .build();
    let tez = s.find_on_battlefield(P0, &TEZZERET_AGENT_OF_BOLAS).unwrap();
    let i = ability_index(&s, tez, "twice the number of artifacts");
    let c = resolve_top(
        &activate(&s, P0, tez, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(c.player(P1).life, 16);
    assert_eq!(c.player(P0).life, 24);
}
