use crate::helpers::*;
use crate::ids::MANA_CONFLUENCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Mana Confluence: {T}, Pay 1 life: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(MANA_CONFLUENCE, "Mana Confluence").with_ability(Ability::mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
