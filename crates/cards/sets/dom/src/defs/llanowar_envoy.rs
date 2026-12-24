use crate::helpers::*;
use crate::ids::LLANOWAR_ENVOY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Llanowar Envoy: {1}{G}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_ENVOY,
        "Llanowar Envoy",
        "{2}{G}",
        &["Elf", "Scout"],
        3,
        2,
    )
    .with_ability(mana_ability(
        vec![mana("{1}{G}")],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
