use crate::helpers::*;
use crate::ids::GILDED_LOTUS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Gilded Lotus: {T}: Add three mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GILDED_LOTUS, "Gilded Lotus", "{5}").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 3,
        }),
    ))
}
