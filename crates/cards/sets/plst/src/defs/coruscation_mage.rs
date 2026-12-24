use crate::helpers::*;
use crate::ids::CORUSCATION_MAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Coruscation Mage: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORUSCATION_MAGE,
        "Coruscation Mage",
        "{1}{R}",
        &["Otter", "Wizard"],
        2,
        2,
    )
    .offspring("{2}")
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
