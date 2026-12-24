//! Behaviour tests for the black The Dark (DRK) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn worms_of_the_earth_keep_lands_away_until_someone_pays() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[WORMS_OF_THE_EARTH])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P0, &[SWAMP]),
        P0,
    );
    let s = resolve_top(&s);
    // P0 declines; P1 pays with 5 damage or two lands.
    let s = option(&s, P0, 2);
    let gone = option(&s, P1, 1);
    assert_eq!(gone.player(P1).life, 15);
    assert!(gone.find_on_battlefield(P0, &WORMS_OF_THE_EARTH).is_none());
    let kept = option(&s, P1, 2);
    assert!(kept.find_on_battlefield(P0, &WORMS_OF_THE_EARTH).is_some());
    let kept = advance_until(&kept, |s| s.turn.step == Step::PrecombatMain);
    let swamp = kept.find_in_hand(P0, &SWAMP).unwrap();
    assert!(
        apply(
            &kept,
            GameAction::play_land(P0, swamp).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn eater_of_the_dead_untaps_only_when_tapped() {
    for tapped in [false, true] {
        let s = Scenario::new().graveyard(P1, &[GRIZZLY_BEARS]);
        let s = if tapped {
            s.battlefield_tapped(P0, &[EATER_OF_THE_DEAD])
        } else {
            s.battlefield(P0, &[EATER_OF_THE_DEAD])
        }
        .build();
        let bears = Target::Object(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap());
        let s =
            resolve_top(&use_ability(&s, P0, &EATER_OF_THE_DEAD, "exile", vec![bears]).unwrap());
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(), tapped);
        assert!(!s.object(bf(&s, P0, &EATER_OF_THE_DEAD)).unwrap().tapped);
    }
}

#[test]
fn curse_artifact_is_escaped_by_sacrificing_the_artifact() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P1, &[SOL_RING])
            .attached(P0, &CURSE_ARTIFACT, P1, &SOL_RING),
        P1,
    );
    let s = resolve_top(&s);
    let ring = bf(&s, P1, &SOL_RING);
    let kept = choose(&s, P1, vec![]);
    assert_eq!(kept.player(P1).life, 18);
    let gone = choose(&s, P1, vec![ring]);
    assert_eq!(gone.player(P1).life, 20);
    assert!(gone.object(ring).is_none());
}

#[test]
fn nameless_race_pays_for_its_size() {
    let s = Scenario::new()
        .hand(P0, &[NAMELESS_RACE])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL, WHITE_KNIGHT, GRIZZLY_BEARS])
        .graveyard(P1, &[DISENCHANT, SHOCK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &NAMELESS_RACE, vec![], Payment::from_pool()));
    // At most 3: the Angel, the Knight and Disenchant.
    let too_many = GameAction::ChooseOption {
        player: P0,
        option: 4,
    };
    assert!(apply(&s, too_many, &ApplyFlags::NONE).is_err());
    let s = option(&s, P0, 3);
    let race = bf(&s, P0, &NAMELESS_RACE);
    assert_eq!((s.power(race), s.toughness(race)), (Some(3), Some(3)));
    assert_eq!(s.player(P0).life, 17);
}

/// Untapped creatures that could have attacked and didn't.
#[test]
fn season_of_the_witch_destroys_those_who_stayed_home() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SEASON_OF_THE_WITCH, GRIZZLY_BEARS, WALL_OF_AIR, SERRA_ANGEL],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = attack(&to_declare_attackers(&s), P0, &[angel], P1);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &WALL_OF_AIR).is_some());
    assert!(s.object(angel).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

#[test]
fn the_fallen_remembers_whom_it_hurt() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FALLEN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fallen = bf(&s, P0, &THE_FALLEN);
    let s = hit_unblocked(&s, fallen);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!((s.turn.active_player, s.player(P1).life), (P0, 17));
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[THE_FALLEN]), P0);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn frankensteins_monster_is_sewn_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FRANKENSTEINS_MONSTER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 5)
        .build();
    let with = |x| {
        resolve_top(&cast_x(
            &s,
            P0,
            &FRANKENSTEINS_MONSTER,
            vec![],
            x,
            Payment::from_pool(),
        ))
    };
    let failed = with(3);
    assert!(
        failed
            .find_in_graveyard(P0, &FRANKENSTEINS_MONSTER)
            .is_some()
    );
    // Two creature cards for X = 2: there's nothing to choose.
    let made = with(2);
    // +2/+0, then +0/+2.
    let made = option(&option(&made, P0, 0), P0, 2);
    let monster = bf(&made, P0, &FRANKENSTEINS_MONSTER);
    assert_eq!(
        (made.power(monster), made.toughness(monster)),
        (Some(2), Some(3))
    );
    assert_eq!(exiled_owned_by(&made, P0).len(), 2);
}
