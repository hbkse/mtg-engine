use crate::helpers::*;
use crate::ids::STANDING_STONES;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Standing Stones: {1}, {T}, Pay 1 life: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STANDING_STONES, "Standing Stones", "{3}").with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap, Cost::PayLife(1)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
