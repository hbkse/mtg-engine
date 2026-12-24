//! Arabian Nights (ARN): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

/// Turn `turn`'s upkeep, with its triggers on the stack.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

/// The creature stays out through its controller's untap steps, and comes
/// back tapped at once when Oubliette leaves.
#[test]
fn oubliette_holds_a_creature_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[OUBLIETTE, DISENCHANT])
        .mana(P0, ManaType::Black, 3)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &OUBLIETTE, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert!(phased_out(&s, bear));
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, bear), "not in P1's untap step");
    let s = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    let oubliette = s.find_on_battlefield(P0, &OUBLIETTE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(oubliette)],
        Payment::from_pool(),
    ));
    assert!(!phased_out(&s, bear));
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn cuombajj_witches_second_target_is_the_opponents_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[CUOMBAJJ_WITCHES])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let witches = bf(&s, P0, &CUOMBAJJ_WITCHES);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = use_ability(
        &s,
        P0,
        &CUOMBAJJ_WITCHES,
        "deals 1 damage",
        vec![Target::Object(lions)],
    )
    .unwrap();
    let s = choose_offered(&s, P1, Target::Object(witches));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.object(witches).unwrap().damage, 1);
}

#[test]
fn guardian_beast_guards_artifacts_only_while_untapped() {
    for tapped in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[DISENCHANT, STEAL_ARTIFACT])
            .battlefield(P0, &[SOL_RING])
            .mana(P1, ManaType::White, 2)
            .mana(P1, ManaType::Blue, 4);
        let s = if tapped {
            s.battlefield_tapped(P0, &[GUARDIAN_BEAST])
        } else {
            s.battlefield(P0, &[GUARDIAN_BEAST])
        }
        .build();
        let ring = Target::Object(bf(&s, P0, &SOL_RING));
        let stolen = try_cast(&s, P1, &STEAL_ARTIFACT, vec![ring], Payment::from_pool());
        if tapped {
            assert!(
                resolve_top(&stolen.unwrap())
                    .find_on_battlefield(P1, &SOL_RING)
                    .is_some()
            );
        } else if let Ok(s) = stolen {
            let s = resolve_top(&s);
            assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
            assert!(s.find_on_battlefield(P1, &STEAL_ARTIFACT).is_none());
        }
        let s = resolve_top(&cast(&s, P1, &DISENCHANT, vec![ring], Payment::from_pool()));
        assert_eq!(s.find_on_battlefield(P0, &SOL_RING).is_none(), tapped);
    }
}

#[test]
fn khabal_ghoul_grows_for_each_creature_that_died() {
    let s = Scenario::new()
        .hand(P0, &[PYROCLASM])
        .battlefield(P0, &[KHABAL_GHOUL, CASTLE])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .counters(P0, &KHABAL_GHOUL, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    let s = through_end_step(&s);
    let ghoul = s.object(bf(&s, P0, &KHABAL_GHOUL)).unwrap();
    assert_eq!(ghoul.counter(&CounterKind::PlusOnePlusOne), 5);
}
