use crate::helpers::*;
use crate::ids::OROCHI_LEAFCALLER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;

// Orochi Leafcaller: {G}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OROCHI_LEAFCALLER,
        "Orochi Leafcaller",
        "{G}",
        &["Snake", "Shaman"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![mana("{G}")],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
