//! Scourge (SCG): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Chill Haunting: X is how many creature cards were exiled for it.
#[test]
fn chill_haunting_shrinks_by_the_exiled_cards() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, STORM_CROW, SHOCK])
        .hand(P0, &[CHILL_HAUNTING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let cast_exiling = |cards: &[&OracleId]| {
        let exile = |c: &&OracleId| AdditionalCost::Exile(s.find_in_graveyard(P0, c).unwrap());
        let payment = Payment {
            additional: cards.iter().map(exile).collect(),
            ..Payment::from_pool()
        };
        try_cast(
            &s,
            P0,
            &CHILL_HAUNTING,
            vec![Target::Object(giant)],
            payment,
        )
    };
    assert!(cast_exiling(&[&SHOCK]).is_err());
    let s = resolve_top(&cast_exiling(&[&GRIZZLY_BEARS, &STORM_CROW]).unwrap());
    assert_eq!(pt(&s, giant), (1, 1));
}

/// Lethal Vapors: whoever ends it skips their next turn.
#[test]
fn lethal_vapors_costs_a_turn_to_end() {
    let s = Scenario::new()
        .battlefield(P0, &[LETHAL_VAPORS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let vapors = bf(&s, P0, &LETHAL_VAPORS);
    let i = ability_index(&s, vapors, "skip");
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&activate(&s, P1, vapors, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &LETHAL_VAPORS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0);
}

/// Cabal Interrogator: X cards revealed, one of them discarded.
#[test]
fn cabal_interrogator_questions_a_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[CABAL_INTERROGATOR])
        .hand(P1, &[SHOCK, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let interrogator = bf(&s, P0, &CABAL_INTERROGATOR);
    let i = ability_index(&s, interrogator, "reveals X");
    let target = vec![Target::Player(P1)];
    let s = activate_x(&s, P0, interrogator, i, target, Payment::from_pool(), 2).unwrap();
    let s = resolve_top(&s);
    let shown = [&SHOCK, &HILL_GIANT].map(|c| s.find_in_hand(P1, c).unwrap());
    let s = choose(&s, P1, shown.to_vec());
    let s = choose(&s, P0, vec![shown[1]]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Clutch of Undeath: strength for a Zombie, weakness for anything else.
#[test]
fn clutch_of_undeath_favors_zombies() {
    for (host, expected) in [(SCATHE_ZOMBIES, (5, 5)), (SHIVAN_DRAGON, (2, 2))] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&host))
            .attached(P0, &CLUTCH_OF_UNDEATH, P0, &host)
            .build();
        assert_eq!(pt(&s, bf(&s, P0, &host)), expected);
    }
}

/// Putrid Raptor's and Zombie Cutthroat's morph costs aren't mana.
#[test]
fn morphs_paid_with_a_zombie_card_and_with_life() {
    let s = Scenario::new()
        .hand(P0, &[PUTRID_RAPTOR, ZOMBIE_CUTTHROAT, SCATHE_ZOMBIES])
        .mana(P0, ManaType::Black, 6)
        .build();
    let (s, raptor) = play_face_down(&s, P0, &PUTRID_RAPTOR);
    let (s, cutthroat) = play_face_down(&s, P0, &ZOMBIE_CUTTHROAT);
    let up = |s: &GameState, permanent, additional| {
        let action = GameAction::TurnFaceUp {
            player: P0,
            permanent,
            payment: Payment {
                alternative: Some(AlternativeCost::Morph),
                additional,
                ..Payment::default()
            },
            x: 0,
        };
        act(s, action)
    };
    let zombies = s.find_in_hand(P0, &SCATHE_ZOMBIES).unwrap();
    let s = up(&s, raptor, vec![AdditionalCost::Discard(zombies)]);
    assert_eq!(pt(&s, raptor), (4, 4));
    let s = up(&s, cutthroat, vec![]);
    assert_eq!(pt(&s, cutthroat), (3, 4));
    assert_eq!(s.player(P0).life, 15);
}

/// Decree of Pain: a card for each creature destroyed; cycled, -2/-2.
#[test]
fn decree_of_pain_draws_for_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, STORM_CROW])
        .hand(P0, &[DECREE_OF_PAIN])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 8)
        .build();
    let cycled = resolve_top(&cycle(&s, P0, &DECREE_OF_PAIN));
    assert_eq!(cycled.permanents().count(), 1);
    let s = play(&s, P0, &DECREE_OF_PAIN, vec![]);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Fatal Mutation destroys the creature turned face up.
#[test]
fn fatal_mutation_kills_the_unmasked() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_MUTATION, ZOMBIE_CUTTHROAT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let (s, cutthroat) = play_face_down(&s, P0, &ZOMBIE_CUTTHROAT);
    let s = play(&s, P0, &FATAL_MUTATION, vec![Target::Object(cutthroat)]);
    let s = resolve_top(&turn_face_up(&s, P0, cutthroat, 0));
    assert!(s.find_in_graveyard(P0, &ZOMBIE_CUTTHROAT).is_some());
}

/// Tendrils of Agony with storm.
#[test]
fn tendrils_of_agony_storms() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, TENDRILS_OF_AGONY])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let target = vec![Target::Player(P1)];
    let mut s = cast(
        &s,
        P0,
        &TENDRILS_OF_AGONY,
        target.clone(),
        Payment::from_pool(),
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(_) => choose_targets(&s, P0, target.clone()),
            None => resolve_top(&s),
        };
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 14));
}
