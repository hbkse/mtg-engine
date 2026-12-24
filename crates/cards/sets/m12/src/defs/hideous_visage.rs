use crate::helpers::*;
use crate::ids::HIDEOUS_VISAGE;
use mtg_engine_core::ability::Keyword::Intimidate;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hideous Visage: Creatures you control gain intimidate until end of turn. (Each of those creatures can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HIDEOUS_VISAGE, "Hideous Visage", "{2}{B}").spell(
        vec![],
        // Rule 611.2c: the creatures you control as it resolves.
        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Intimidate),
    )
}
