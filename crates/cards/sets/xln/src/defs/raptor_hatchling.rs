use crate::helpers::*;
use crate::ids::RAPTOR_HATCHLING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Raptor Hatchling: Enrage — Whenever this creature is dealt damage, create a 3/3 green Dinosaur creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPTOR_HATCHLING,
        "Raptor Hatchling",
        "{1}{R}",
        &["Dinosaur"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("xln", token_ids::DINOSAUR_3_3_GREEN_TRAMPLE), 1),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, create a 3/3 green Dinosaur creature token with trample."),
    )
}
