//! Behaviour tests for the red Arabian Nights (ARN) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn ali_from_cairo_keeps_damage_from_going_below_one_life() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_AXE])
        .battlefield(P1, &[ALI_FROM_CAIRO])
        .life(P1, 3)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_AXE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&s).player(P1).life, 1);
}

/// "Creatures it was blocking that had become blocked by only this creature
/// this combat become unblocked."
#[test]
fn ydwen_efreet_leaves_combat_on_a_lost_flip() {
    let mut results = vec![];
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[YDWEN_EFREET])
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        let s = block(&s, P1, bf(&s, P1, &YDWEN_EFREET), bears);
        let s = advance_until(&resolve_top(&s), |s| s.turn.step == Step::EndOfCombat);
        let died = s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none();
        assert_eq!(s.player(P1).life, if died { 20 } else { 18 });
        results.push(died);
    }
    assert!(results.contains(&true) && results.contains(&false));
}
