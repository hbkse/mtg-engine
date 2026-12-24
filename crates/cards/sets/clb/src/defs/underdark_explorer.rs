use crate::ids::UNDERDARK_EXPLORER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Underdark Explorer: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, you take the initiative.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERDARK_EXPLORER,
        "Underdark Explorer",
        "{4}{B}",
        &["Lizard", "Warrior"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
}
