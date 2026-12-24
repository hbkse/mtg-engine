use crate::helpers::*;
use crate::ids::FIREMIND_VESSEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Firemind Vessel: This artifact enters tapped.
// {T}: Add two mana of different colors.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIREMIND_VESSEL, "Firemind Vessel", "{4}")
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::DifferentColors {
                options: all_colors(),
                counts: vec![1, 1],
            }),
        ))
}
