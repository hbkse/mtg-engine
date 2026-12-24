use crate::helpers::*;
use crate::ids::QUIRION_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Quirion Sentinel: When this creature enters, add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUIRION_SENTINEL,
        "Quirion Sentinel",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }))
        .with_text("When this creature enters, add one mana of any color."),
    )
}
