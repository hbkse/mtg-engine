use crate::helpers::*;
use crate::ids::LOTUS_PETAL;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Lotus Petal: {T}, Sacrifice this artifact: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LOTUS_PETAL, "Lotus Petal", "{0}").with_ability(mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
