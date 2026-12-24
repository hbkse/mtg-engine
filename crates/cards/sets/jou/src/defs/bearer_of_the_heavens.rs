use crate::helpers::*;
use crate::ids::BEARER_OF_THE_HEAVENS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bearer of the Heavens: When this creature dies, destroy all permanents at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEARER_OF_THE_HEAVENS,
        "Bearer of the Heavens",
        "{7}{R}",
        &["Giant"],
        10,
        10,
    )
    .with_ability(
        Ability::when_dies(at_next_end_step(Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent(),
        ))))
        .with_text("When this creature dies, destroy all permanents at the beginning of the next end step."),
    )
}
