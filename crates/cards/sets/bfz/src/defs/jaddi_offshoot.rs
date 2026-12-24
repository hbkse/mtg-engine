use crate::helpers::*;
use crate::ids::JADDI_OFFSHOOT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jaddi Offshoot: Defender
// Landfall — Whenever a land you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JADDI_OFFSHOOT, "Jaddi Offshoot", "{G}", &["Plant"], 0, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::gain_life(1))
                .with_text("Landfall — Whenever a land you control enters, you gain 1 life."),
        )
}
