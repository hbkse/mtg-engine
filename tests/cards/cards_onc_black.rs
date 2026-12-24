//! Behaviour tests for the black cards of Phyrexia: All Will Be One Commander
//! (ONC), each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn geths_summons_takes_from_a_corrupted_opponent_too() {
    let board = |poison| {
        let mut s = Scenario::new()
            .hand(P0, &[GETHS_SUMMONS])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 4)
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let summon = |s: &GameState, targets: Vec<Target>| {
        try_cast(s, P0, &GETHS_SUMMONS, targets, Payment::from_pool())
    };
    let both = |s: &GameState| {
        vec![
            Target::Object(s.player(P0).graveyard[0]),
            Target::Object(s.player(P1).graveyard[0]),
        ]
    };
    let s = board(2);
    assert!(summon(&s, both(&s)).is_err());
    assert!(summon(&s, both(&s)[1..].to_vec()).is_err());
    let one = resolve_top(&summon(&s, both(&s)[..1].to_vec()).unwrap());
    assert!(one.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = board(3);
    let two = resolve_top(&summon(&s, both(&s)).unwrap());
    assert!(two.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(two.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let theirs = vec![Target::Unchosen, both(&s)[1]];
    let theirs = resolve_top(&summon(&s, theirs).unwrap());
    assert!(theirs.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(theirs.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

#[test]
fn monumental_corruption_draws_and_drains_by_your_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[MONUMENTAL_CORRUPTION])
        .battlefield(P0, &[SOL_RING, MEMNITE])
        .battlefield(P1, &[SOL_RING])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONUMENTAL_CORRUPTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn phyresis_outbreak_shrinks_their_creatures_by_their_poison() {
    let mut s = Scenario::new()
        .hand(P0, &[PHYRESIS_OUTBREAK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    s.player_mut(P1).set_poison(1);
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &PHYRESIS_OUTBREAK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).poison(), 2);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(pt(&s, angel), (2, 2), "the new counter counts");
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    s.player_mut(P1).set_poison(3);
    assert_eq!(pt(&s, angel), (2, 2), "the amount is set");
}
