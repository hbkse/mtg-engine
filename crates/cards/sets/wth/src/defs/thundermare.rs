use crate::ids::THUNDERMARE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thundermare: Haste. When this creature enters, tap all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERMARE,
        "Thundermare",
        "{5}{R}",
        &["Elemental", "Horse"],
        5,
        5,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Matching(
            ObjectFilter::creature().other(),
        )))
        .with_text("When this creature enters, tap all other creatures."),
    )
}
