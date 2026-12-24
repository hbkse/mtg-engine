use crate::helpers::*;
use crate::ids::VIRIDIAN_ACOLYTE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;

// Viridian Acolyte: {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRIDIAN_ACOLYTE,
        "Viridian Acolyte",
        "{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
