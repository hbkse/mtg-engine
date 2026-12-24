use crate::ids::DENIZEN_OF_THE_DEEP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Denizen of the Deep: When this creature enters, return each other creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DENIZEN_OF_THE_DEEP,
        "Denizen of the Deep",
        "{6}{U}{U}",
        &["Serpent"],
        11,
        11,
    )
    .with_ability(
        Ability::when_enters(Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::creature().you_control().other(),
        )))
        .with_text(
            "When this creature enters, return each other creature you control to its owner's hand.",
        ),
    )
}
