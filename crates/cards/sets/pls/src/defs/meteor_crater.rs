use crate::helpers::*;
use crate::ids::METEOR_CRATER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Meteor Crater: {T}: Choose a color of a permanent you control. Add one mana of that color.
pub fn card() -> CardDefinition {
    CardDefinition::land(METEOR_CRATER, "Meteor Crater").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::AnyCombination {
            count: Amount::Fixed(1),
            options: all_colors(),
            colors_of: Some(ObjectFilter::permanent().you_control()),
        }),
    ))
}
