use crate::helpers::*;
use crate::ids::PHYREXIAN_ALTAR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Phyrexian Altar: Sacrifice a creature: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_ALTAR, "Phyrexian Altar", "{3}").with_ability(mana_ability(
        vec![Cost::SacrificeMatching(creatures_you_control())],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
