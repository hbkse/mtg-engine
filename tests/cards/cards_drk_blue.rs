//! Behaviour tests for the blue The Dark (DRK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Tangle Kelp: it taps the creature; the creature stays tapped through its
/// controller's untap step only if it attacked during that player's last
/// turn.
#[test]
fn tangle_kelp_holds_attackers() {
    let run = |attacks: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[TANGLE_KELP])
            .battlefield(P1, &[ISLAND])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = if attacks {
            attack(&to_declare_attackers(&s), P0, &[bears], P1)
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            s.turn.number == 2 && s.turn.step == Step::PrecombatMain
        });
        let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
        let kelp = s.find_in_hand(P1, &TANGLE_KELP).unwrap();
        let s = cast_from(
            &s,
            P1,
            kelp,
            vec![Target::Object(bears)],
            Payment::tap(&[island]),
        );
        let s = resolve_stack(&s.unwrap());
        assert!(s.object(bears).unwrap().tapped);
        let at = |turn| {
            let s = advance_until(&s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep);
            s.object(bears).unwrap().tapped
        };
        (at(3), at(5))
    };
    assert_eq!(run(true), (true, false), "it didn't attack on turn 3");
    assert_eq!(run(false), (false, false));
}

#[test]
fn giant_shark_smells_blood() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[GIANT_SHARK, ISLAND])
        .battlefield(P1, &[WALL_OF_AIR, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let (shark, wall) = (bf(&s, P0, &GIANT_SHARK), bf(&s, P1, &WALL_OF_AIR));
    for hurt in [true, false] {
        let s = if hurt {
            resolve_top(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Object(wall)],
                Payment::from_pool(),
            ))
        } else {
            s.clone()
        };
        let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[shark], P1));
        let s = resolve_stack(&block(&s, P1, wall, shark));
        assert_eq!(s.power(shark), Some(if hurt { 6 } else { 4 }));
        assert_eq!(s.has_keyword(shark, Keyword::Trample), hurt);
    }
}

#[test]
fn mana_vortex_is_countered_without_a_land_and_eats_lands() {
    let cast_it = |s: Scenario| {
        let s = s
            .hand(P0, &[MANA_VORTEX])
            .mana(P0, ManaType::Blue, 3)
            .build();
        resolve_top(&cast(&s, P0, &MANA_VORTEX, vec![], Payment::from_pool()))
    };
    let s = cast_it(Scenario::new());
    assert!(s.find_in_graveyard(P0, &MANA_VORTEX).is_some());
    let s = cast_it(
        Scenario::new()
            .battlefield(P0, &[FOREST, ISLAND])
            .battlefield(P1, &[FOREST]),
    );
    let s = choose(&s, P0, vec![bf(&s, P0, &FOREST)]);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &MANA_VORTEX).is_some());
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[MANA_VORTEX])
            .battlefield(P1, &[FOREST]),
        P1,
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &MANA_VORTEX).is_none());
}
