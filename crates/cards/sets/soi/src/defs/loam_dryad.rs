use crate::helpers::*;
use crate::ids::LOAM_DRYAD;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Loam Dryad: {T}, Tap an untapped creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOAM_DRYAD, "Loam Dryad", "{G}", &["Dryad", "Horror"], 1, 2)
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::tap_matching(creatures_you_control().tapped(false), 1),
            ],
            Effect::produce(ManaProduce::Choice {
                options: all_colors().to_vec(),
                count: 1,
            }),
        ))
}
