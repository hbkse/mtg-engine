use crate::helpers::*;
use crate::ids::BLACK_LOTUS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Black Lotus: {T}, Sacrifice this artifact: Add three mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLACK_LOTUS, "Black Lotus", "{0}").with_ability(mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 3,
        }),
    ))
}
