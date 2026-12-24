use crate::ids::SHRIEKING_MOGG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shrieking Mogg: Haste
// When this creature enters, tap all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRIEKING_MOGG,
        "Shrieking Mogg",
        "{1}{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Matching(
            ObjectFilter::creature().other(),
        )))
        .with_text("When this creature enters, tap all other creatures."),
    )
}
