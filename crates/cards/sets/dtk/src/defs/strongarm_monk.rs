use crate::helpers::*;
use crate::ids::STRONGARM_MONK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Strongarm Monk: Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGARM_MONK,
        "Strongarm Monk",
        "{4}{W}",
        &["Human", "Monk"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            pump_team(1, 1),
        )
        .with_text("Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn."),
    )
}
