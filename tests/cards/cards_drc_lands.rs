//! Aetherdrift Commander (DRC) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Accursed Duneyard: regenerates a Zombie (or another undead), not a Bear.
#[test]
fn accursed_duneyard_regenerates_the_undead() {
    let s = Scenario::new()
        .battlefield(P0, &[ACCURSED_DUNEYARD, GRIZZLY_BEARS])
        .battlefield(P1, &[WALKING_CORPSE])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let corpse = bf(&s, P1, &WALKING_CORPSE);
    let regenerate = |target| {
        use_ability(
            &s,
            P0,
            &ACCURSED_DUNEYARD,
            "Regenerate",
            vec![Target::Object(target)],
        )
    };
    assert!(regenerate(bears).is_err());
    let s = resolve_top(&regenerate(corpse).unwrap());
    let s = play(&s, P0, &MURDER, vec![Target::Object(corpse)]);
    assert!(s.object(corpse).unwrap().tapped, "regenerated");
    assert!(s.battlefield.contains(&corpse));
}
