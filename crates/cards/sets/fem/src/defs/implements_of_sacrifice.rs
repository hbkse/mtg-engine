use crate::helpers::*;
use crate::ids::IMPLEMENTS_OF_SACRIFICE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Implements of Sacrifice: {1}, {T}, Sacrifice this artifact: Add two mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPLEMENTS_OF_SACRIFICE, "Implements of Sacrifice", "{2}")
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            }),
        ))
}
