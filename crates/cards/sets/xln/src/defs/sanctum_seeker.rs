use crate::helpers::*;
use crate::ids::SANCTUM_SEEKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sanctum Seeker: Whenever a Vampire you control attacks, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_SEEKER,
        "Sanctum Seeker",
        "{2}{B}{B}",
        &["Vampire", "Knight"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().subtype("Vampire").you_control()),
            vec![],
            drain(1),
        )
        .with_text("Whenever a Vampire you control attacks, each opponent loses 1 life and you gain 1 life."),
    )
}
