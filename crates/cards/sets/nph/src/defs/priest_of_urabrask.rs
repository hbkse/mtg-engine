use crate::ids::PRIEST_OF_URABRASK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Priest of Urabrask: When this creature enters, add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_URABRASK,
        "Priest of Urabrask",
        "{2}{R}",
        &["Phyrexian", "Human", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Red,
            ManaType::Red,
            ManaType::Red,
        ])))
        .with_text("When this creature enters, add {R}{R}{R}."),
    )
}
