//! Behaviour tests for the white Limited Edition Alpha (LEA) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A ground creature may block Benalish Hero, and with it the Pegasus it
/// couldn't block, and the attacking player divides its damage.
#[test]
fn benalish_hero_and_mesa_pegasus_band() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BENALISH_HERO, MESA_PEGASUS])
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let [hero, pegasus] = [&BENALISH_HERO, &MESA_PEGASUS].map(|c| bf(&s, P0, c));
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = attack_banding(&s, P0, &[hero, pegasus], &[&[hero, pegasus]], P1);
    let s = block(&to_declare_blockers(&s), P1, wurm, hero);
    assert_eq!(s.object(wurm).unwrap().blocking, [hero, pegasus]);
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::AssignCombatDamage { player: P0, attacker, .. }) if attacker == wurm
    ));
}
