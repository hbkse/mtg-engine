//! Amplify (rule 702.38): as it enters, reveal any number of cards from
//! your hand that share a creature type with it; N +1/+1 counters for each.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

const BEAST: OracleId = OracleId::from_static("test-beast");

fn bear(amplify: &[u32]) -> CardDefinition {
    amplify.iter().fold(
        CardDefinition::creature(BEAST, "Amplifier", "{0}", &["Bear"], 3, 3),
        |c, n| c.with_ability(Ability::amplify(*n)),
    )
}

fn candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EnterRevealing { candidates, .. }) => candidates.clone(),
        other => panic!("expected amplify's choice, got {other:?}"),
    }
}

fn enter(s: &GameState) -> GameState {
    resolve_top(&cast(s, P0, &BEAST, vec![], Payment::default()))
}

/// Rule 702.38a: only cards in hand that share a creature type; any number,
/// none included; they stay in hand, revealed.
#[test]
fn rule_702_38a_amplify_reveals_cards_that_share_a_type() {
    let s = Scenario::new()
        .card_in_hand(P0, bear(&[2]))
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = enter(&s);
    let bears = candidates(&s);
    assert_eq!(bears.len(), 2, "the two Bears in hand");
    let all = choose(&s, P0, bears.clone());
    let id = all.find_on_battlefield(P0, &BEAST).unwrap();
    assert_eq!(all.power(id), Some(7));
    assert_eq!(all.player(P0).hand.len(), 4);
    let one = choose(&s, P0, vec![bears[0]]);
    assert_eq!(one.power(id), Some(5));
    assert_eq!(choose(&s, P0, vec![]).power(id), Some(3));
    let twice = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears[0], bears[0]],
    };
    assert!(apply(&s, twice, &ApplyFlags::default()).is_err());
}

/// With no such card, there's nothing to ask.
#[test]
fn amplify_with_nothing_to_reveal_isnt_asked() {
    let s = Scenario::new()
        .card_in_hand(P0, bear(&[2]))
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let s = enter(&s);
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &BEAST).unwrap();
    assert_eq!(s.power(id), Some(3));
}

/// Rule 702.38b: each instance works separately, and may reveal the same
/// card.
#[test]
fn rule_702_38b_each_amplify_works_separately() {
    let s = Scenario::new()
        .card_in_hand(P0, bear(&[1, 3]))
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = enter(&s);
    let s = choose(&s, P0, candidates(&s));
    let s = choose(&s, P0, candidates(&s));
    let id = s.find_on_battlefield(P0, &BEAST).unwrap();
    assert_eq!(s.power(id), Some(7));
}

/// Rule 702.38a: a card entering with it can't be revealed.
#[test]
fn amplify_cant_reveal_a_card_entering_with_it() {
    let both = CardDefinition::sorcery(OracleId::new("all in"), "all in", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_hand()
                .you_control()
                .with_type(CardType::Creature),
        )),
    );
    let s = Scenario::new()
        .card_in_hand(P0, bear(&[1]))
        .hand(P0, &[BEAR_CUB])
        .card_in_hand(P0, both)
        .build();
    let card = s.find_in_hand_named(P0, "all in").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &BEAST).unwrap();
    assert_eq!(s.power(id), Some(3));
}
