use crate::helpers::*;
use crate::ids::PHYREXIAN_LENS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Phyrexian Lens: {T}, Pay 1 life: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_LENS, "Phyrexian Lens", "{3}").with_ability(mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
