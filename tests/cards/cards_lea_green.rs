//! Limited Edition Alpha (LEA): green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Piles are assigned at random; a creature blocks its pile's attacker only
/// if it could (the bears can't block the flier).
#[test]
fn camouflage_assigns_piles_at_random() {
    let mut seen = [false, false];
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[HILL_GIANT, SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[CAMOUFLAGE])
            .build();
        let (giant, angel) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &SERRA_ANGEL));
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&to_declare_attackers(&s), P0, &[giant, angel], P1);
        let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
        let s = play(&s, P0, &CAMOUFLAGE, vec![]);
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
        assert!(
            matches!(&s.pending, Some(Decision::DivideBlockers { player: P1, attackers })
            if attackers.len() == 2)
        );
        let s = block(&s, P1, bears, angel);
        assert!(!s.object(angel).unwrap().blocked);
        seen[usize::from(s.object(giant).unwrap().blocked)] = true;
    }
    assert_eq!(seen, [true, true]);
}
