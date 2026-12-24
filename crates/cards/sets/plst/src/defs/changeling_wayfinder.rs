use crate::helpers::*;
use crate::ids::CHANGELING_WAYFINDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Changeling Wayfinder: Changeling (This card is every creature type.)
// When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANGELING_WAYFINDER,
        "Changeling Wayfinder",
        "{3}",
        &["Shapeshifter"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(search_basic_lands(1, CardDestination::Hand)),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
