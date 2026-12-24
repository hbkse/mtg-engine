use crate::helpers::*;
use crate::ids::SOULBLADE_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Soulblade Djinn: Flying
// Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULBLADE_DJINN,
        "Soulblade Djinn",
        "{3}{U}{U}",
        &["Djinn"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            pump_team(1, 1),
        )
        .with_text("Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn."),
    )
}
