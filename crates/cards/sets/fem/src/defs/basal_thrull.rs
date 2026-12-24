use crate::helpers::*;
use crate::ids::BASAL_THRULL;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Basal Thrull: {T}, Sacrifice this creature: Add {B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BASAL_THRULL, "Basal Thrull", "{B}{B}", &["Thrull"], 1, 2)
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; 2])),
        ))
}
