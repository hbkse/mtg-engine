//! Behaviour tests for the white cards of The Brothers' War Commander (BRC),
//! each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::PhasedOut)
}

#[test]
fn disciple_of_caelus_nin_phases_out_what_nobody_chose_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[DISCIPLE_OF_CAELUS_NIN])
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, SOL_RING, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT, MOUNTAIN, ISLAND])
        .mana(P0, ManaType::White, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISCIPLE_OF_CAELUS_NIN,
        vec![],
        Payment::from_pool(),
    ));
    let mine: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != bears)
        .collect();
    assert_eq!(mine.len(), 6);
    let disciple = bf(&s, P0, &DISCIPLE_OF_CAELUS_NIN);
    // You choose first, at most five.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: mine.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let four: Vec<ObjectId> = mine.into_iter().filter(|id| *id != disciple).collect();
    let s = choose(&s, P0, four);
    let s = choose(&s, P1, vec![giant]);
    assert!(phased_out(&s, bears));
    assert!(phased_out(&s, mountain));
    assert!(!phased_out(&s, ring) && !phased_out(&s, giant));
    assert!(!phased_out(&s, disciple), "never itself, though unchosen");
    // They can't phase in while the Disciple is there.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(phased_out(&s, mountain));
}

fn sanwell_board(library: &[OracleId]) -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SANWELL_AVENGER_ACE, ORNITHOPTER, SHORT_SWORD])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P0, library)
        .build()
}

#[test]
fn sanwell_casts_a_vehicle_or_artifact_creature_from_six_cards() {
    let s = sanwell_board(&[
        SMUGGLERS_COPTER,
        MEMNITE,
        SOL_RING,
        GRIZZLY_BEARS,
        FOREST,
        FOREST,
        SERRA_ANGEL,
    ]);
    let sanwell = bf(&s, P0, &SANWELL_AVENGER_ACE);
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&attack(&s, P0, &[sanwell], P1));
    assert_eq!(s.exile.len(), 6);
    let ring = exiled(&s, &SOL_RING);
    let copter = exiled(&s, &SMUGGLERS_COPTER);
    assert!(
        cast_from(&s, P0, ring, vec![], Payment::tap(&lands[..1])).is_err(),
        "neither a Vehicle nor an artifact creature"
    );
    assert!(
        cast_from(&s, P0, copter, vec![], free()).is_err(),
        "its costs are paid"
    );
    let s = cast_from(&s, P0, copter, vec![], Payment::tap(&lands[..2])).unwrap();
    assert!(s.exile.is_empty(), "the rest are back in the library");
    assert_eq!(s.player(P0).library.len(), 6);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&SERRA_ANGEL),
        "they went to the bottom"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SMUGGLERS_COPTER).is_some());
}

#[test]
fn sanwell_takes_no_damage_while_an_artifact_creature_attacks() {
    for with_thopter in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SANWELL_AVENGER_ACE, ORNITHOPTER])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build();
        let sanwell = bf(&s, P0, &SANWELL_AVENGER_ACE);
        let mut attackers = vec![sanwell];
        if with_thopter {
            attackers.push(bf(&s, P0, &ORNITHOPTER));
        }
        let mut s = resolve_top(&attack(&s, P0, &attackers, P1));
        if s.pending.is_some() {
            s = option(&s, P0, 0);
        }
        let s = to_declare_blockers(&s);
        let s = block(&s, P1, bf(&s, P1, &HILL_GIANT), sanwell);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(
            s.find_on_battlefield(P0, &SANWELL_AVENGER_ACE).is_some(),
            with_thopter
        );
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none() || with_thopter);
    }
}

fn scholar_search(their_lands: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SCHOLAR_OF_NEW_HORIZONS, GRIZZLY_BEARS, FOREST])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &vec![ISLAND; their_lands])
        .library(P0, &[FOREST, PLAINS, SERRA_ANGEL])
        .build();
    let scholar = bf(&s, P0, &SCHOLAR_OF_NEW_HORIZONS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, scholar, "Search your library");
    // The counter may come from any permanent you control.
    let paid = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            bears,
            CounterKind::PlusOnePlusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, scholar, i, vec![], Payment::from_pool()).is_err());
    let s = activate(&s, P0, scholar, i, vec![], paid).unwrap();
    assert_eq!(pt(&s, bears), (2, 2));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    choose(&s, P0, vec![plains])
}

#[test]
fn scholar_of_new_horizons_puts_the_plains_in_hand_or_onto_the_battlefield() {
    let hand = scholar_search(1);
    assert!(hand.pending.is_none(), "not more lands than you");
    assert!(hand.find_in_hand(P0, &PLAINS).is_some());
    let offered = scholar_search(2);
    let declined = option(&offered, P0, 0);
    assert!(declined.find_in_hand(P0, &PLAINS).is_some());
    let put = option(&offered, P0, 1);
    assert!(put.object(bf(&put, P0, &PLAINS)).unwrap().tapped);
    assert!(put.find_in_hand(P0, &PLAINS).is_none());
    assert_eq!(put.player(P0).library.len(), 2);
}

#[test]
fn scholar_of_new_horizons_enters_with_a_counter() {
    let (s, scholar) = cast_creature(&SCHOLAR_OF_NEW_HORIZONS, "{1}{W}");
    assert_eq!(pt(&s, scholar), (2, 2));
}

#[test]
fn kaylas_music_box_plays_its_cards_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYLAS_MUSIC_BOX])
        .library(P0, &[FOREST, SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &KAYLAS_MUSIC_BOX, "Look at the top", vec![]).unwrap());
    let forest = exiled(&s, &FOREST);
    assert!(!s.view_for(P0).object(forest).unwrap().card.unknown);
    assert!(s.view_for(P1).object(forest).unwrap().card.unknown);
    let play = |s: &GameState| {
        let land = GameAction::play_land(P0, forest).build();
        apply(s, land, &ApplyFlags::NONE)
    };
    assert!(play(&s).is_err(), "not until its second ability");
    let mut s = s;
    let music_box = bf(&s, P0, &KAYLAS_MUSIC_BOX);
    s.object_mut(music_box).unwrap().tapped = false;
    let s =
        resolve_top(&use_ability(&s, P0, &KAYLAS_MUSIC_BOX, "Until end of turn", vec![]).unwrap());
    assert!(play(&s).is_ok());
}
