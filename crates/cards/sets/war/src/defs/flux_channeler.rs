use crate::helpers::*;
use crate::ids::FLUX_CHANNELER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flux Channeler: Whenever you cast a noncreature spell, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLUX_CHANNELER,
        "Flux Channeler",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever you cast a noncreature spell, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
