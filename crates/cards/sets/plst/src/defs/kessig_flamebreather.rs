use crate::helpers::*;
use crate::ids::KESSIG_FLAMEBREATHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Kessig Flamebreather: Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KESSIG_FLAMEBREATHER,
        "Kessig Flamebreather",
        "{1}{R}",
        &["Human", "Shaman"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            damage_each_opponent(1),
        )
        .with_text(
            "Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.",
        ),
    )
}
