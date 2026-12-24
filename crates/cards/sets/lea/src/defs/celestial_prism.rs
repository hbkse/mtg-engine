use crate::helpers::*;
use crate::ids::CELESTIAL_PRISM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Celestial Prism: {2}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CELESTIAL_PRISM, "Celestial Prism", "{3}").with_ability(mana_ability(
        vec![mana("{2}"), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
