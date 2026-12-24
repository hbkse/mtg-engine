//! Behaviour tests for the Star Trek Commander (TRC) lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Shore Leave Planet: "This land enters tapped. {T}: Add {U}."
#[test]
fn shore_leave_planet_enters_tapped_and_makes_blue() {
    let s = Scenario::new().hand(P0, &[SHORE_LEAVE_PLANET]).build();
    let s = play_land(&s, P0, &SHORE_LEAVE_PLANET);
    let planet = bf(&s, P0, &SHORE_LEAVE_PLANET);
    assert!(s.object(planet).unwrap().tapped);
    assert!(s.characteristics(planet).unwrap().has_subtype("Planet"));

    let s = Scenario::new()
        .battlefield(P0, &[SHORE_LEAVE_PLANET])
        .hand(P0, &[MEMNITE])
        .build();
    let planet = bf(&s, P0, &SHORE_LEAVE_PLANET);
    let i = s
        .abilities_of(planet)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, planet, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.players[0].mana_pool.get(ManaType::Blue), 1);
}

/// Shore Leave Planet: "{4}{U}: This land becomes a copy of target creature
/// you control until end of turn, except it isn't legendary and it's a Robot
/// artifact in addition to its other types."
#[test]
fn shore_leave_planet_becomes_a_nonlegendary_robot_copy_until_end_of_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHORE_LEAVE_PLANET, ISAMARU_HOUND_OF_KONDA])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &ISAMARU_HOUND_OF_KONDA, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P1, 3)
        .build();
    let planet = bf(&s, P0, &SHORE_LEAVE_PLANET);
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let copying = |at| {
        use_ability(
            &s,
            P0,
            &SHORE_LEAVE_PLANET,
            "copy",
            vec![Target::Object(at)],
        )
    };
    assert!(copying(bears).is_err());
    let s = resolve_top(&copying(isamaru).unwrap());
    // Only the copiable values: no counter. No legend rule: both stay.
    let c = s.characteristics(planet).unwrap();
    assert_eq!(c.name, "Isamaru, Hound of Konda");
    assert_eq!(pt(&s, planet), (2, 2));
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert!(c.has_subtype("Robot") && c.has_subtype("Dog"));
    assert!(!c.has_subtype("Planet"));
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(!c.has_type(CardType::Land));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.object(isamaru).is_some());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let c = s.characteristics(planet).unwrap();
    assert_eq!(c.name, "Shore Leave Planet");
    assert!(c.has_type(CardType::Land) && !c.has_type(CardType::Creature));
}

/// Shore Leave Planet, ruling: it "isn't entering the battlefield when it
/// becomes a copy", so the creature's enters ability doesn't trigger.
#[test]
fn shore_leave_planet_copying_does_not_trigger_enters_abilities() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHORE_LEAVE_PLANET, THRABEN_INSPECTOR])
        .build();
    let inspector = bf(&s, P0, &THRABEN_INSPECTOR);
    let at = vec![Target::Object(inspector)];
    let s = resolve_top(&use_ability(&s, P0, &SHORE_LEAVE_PLANET, "copy", at).unwrap());
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P0, &THRABEN_INSPECTOR)), (1, 2));
}
