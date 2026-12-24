//! Behaviour tests for the lands first reached with Commander 2019 (C19):
//! each test puts the card in a position and checks it does what its oracle
//! text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Outside a Commander game nothing is a commander: it has no target.
#[test]
fn sanctum_of_eternity_taps_for_mana_and_finds_no_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUM_OF_ETERNITY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sanctum = bf(&s, P0, &SANCTUM_OF_ETERNITY);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(use_ability(&s, P0, &SANCTUM_OF_ETERNITY, "Return", vec![bears]).is_err());
    let i = s
        .abilities_of(sanctum)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, sanctum, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

/// Were every permanent a commander: one you own, whoever controls it, on
/// your turn only.
#[test]
fn sanctum_of_eternity_returns_a_commander_you_own() {
    let position = |active: PlayerId| {
        let mut s = Scenario::new()
            .active_player(active)
            .permanent(P0, with_commanders(&SANCTUM_OF_ETERNITY))
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        s.priority = Some(P0);
        s
    };
    let use_it = |s: &GameState, at: ObjectId| {
        use_ability(
            s,
            P0,
            &SANCTUM_OF_ETERNITY,
            "Return",
            vec![Target::Object(at)],
        )
    };
    let s = position(P0);
    assert!(use_it(&s, bf(&s, P1, &GRIZZLY_BEARS)).is_err(), "not yours");
    let returned = resolve_top(&use_it(&s, bf(&s, P0, &HILL_GIANT)).unwrap());
    assert!(returned.find_in_hand(P0, &HILL_GIANT).is_some());
    let theirs = position(P1);
    assert!(use_it(&theirs, bf(&theirs, P0, &HILL_GIANT)).is_err());
}
