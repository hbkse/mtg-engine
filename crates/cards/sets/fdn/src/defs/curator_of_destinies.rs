use crate::ids::CURATOR_OF_DESTINIES;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Curator of Destinies: This spell can't be countered. Flying. When this creature enters, look at the top five cards of your library and separate them into a face-down pile and a face-up pile. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURATOR_OF_DESTINIES,
        "Curator of Destinies",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        self_spell(),
    )))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(
            Effect::separate_piles(
                CardSource::TopOfLibrary(5),
                PlayerRef::EachOpponent,
                CardDestination::Hand,
                CardDestination::Graveyard,
            )
            .face_down_pile(),
        )
        .with_text("When this creature enters, look at the top five cards of your library and separate them into a face-down pile and a face-up pile. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard."),
    )
}

/// This spell, while it's on the stack.
fn self_spell() -> ObjectFilter {
    ObjectFilter::spell().this()
}
