use crate::helpers::*;
use crate::ids::WIREWOOD_CHANNELER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wirewood Channeler: {T}: Add X mana of any one color, where X is the number of Elves on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIREWOOD_CHANNELER,
        "Wirewood Channeler",
        "{3}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: number_of("Elf"),
        }),
    ))
}
