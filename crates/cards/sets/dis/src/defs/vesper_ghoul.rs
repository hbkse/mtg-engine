use crate::helpers::*;
use crate::ids::VESPER_GHOUL;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Vesper Ghoul: {T}, Pay 1 life: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VESPER_GHOUL,
        "Vesper Ghoul",
        "{2}{B}",
        &["Zombie", "Druid"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
