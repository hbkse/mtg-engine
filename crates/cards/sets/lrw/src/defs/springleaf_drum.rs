use crate::helpers::*;
use crate::ids::SPRINGLEAF_DRUM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Springleaf Drum: {T}, Tap an untapped creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPRINGLEAF_DRUM, "Springleaf Drum", "{1}").with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::tap_matching(creatures_you_control().tapped(false), 1),
        ],
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: None,
            rider: None,
            persistent: false,
        },
    ))
}
