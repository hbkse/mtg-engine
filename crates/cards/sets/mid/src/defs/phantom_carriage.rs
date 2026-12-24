use crate::ids::PHANTOM_CARRIAGE;
use mtg_engine_core::ability::{Ability, Keyword, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Phantom Carriage: Flying
// When this creature enters, you may search your library for a card with flashback or disturb, put it into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_CARRIAGE,
        "Phantom Carriage",
        "{4}{U}{U}",
        &["Spirit"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library()
                        .with_keyword_ability(KeywordAbility::Flashback, true),
                    ObjectFilter::card_in_library()
                        .with_keyword_ability(KeywordAbility::Disturb, true),
                ]),
                1,
                CardDestination::Graveyard,
            )),
        })
        .with_text("When this creature enters, you may search your library for a card with flashback or disturb, put it into your graveyard, then shuffle."),
    )
}
