use crate::helpers::*;
use crate::ids::ARTIFICERS_ASSISTANT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Artificer's Assistant: Flying
// Whenever you cast a historic spell, scry 1. (Artifacts, legendaries, and Sagas are historic. To scry 1, look at the top card of your library, then you may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARTIFICERS_ASSISTANT,
        "Artificer's Assistant",
        "{U}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(historic_spell_cast(), vec![], Effect::scry(1))
            .with_text("Whenever you cast a historic spell, scry 1."),
    )
}
