use crate::helpers::*;
use crate::ids::PRESCIENT_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prescient Chimera: Flying
// Whenever you cast an instant or sorcery spell, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRESCIENT_CHIMERA,
        "Prescient Chimera",
        "{3}{U}{U}",
        &["Chimera"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(you_cast_instant_or_sorcery(), vec![], Effect::scry(1))
            .with_text("Whenever you cast an instant or sorcery spell, scry 1."),
    )
}
