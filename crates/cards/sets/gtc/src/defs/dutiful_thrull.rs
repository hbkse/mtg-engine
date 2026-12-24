use crate::helpers::*;
use crate::ids::DUTIFUL_THRULL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dutiful Thrull: {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUTIFUL_THRULL, "Dutiful Thrull", "{W}", &["Thrull"], 1, 1)
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        )
}
