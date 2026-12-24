use crate::ids::MWONVULI_BEAST_TRACKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mwonvuli Beast Tracker: When this creature enters, search your library for a creature card with deathtouch, hexproof, reach, or trample and reveal it. Shuffle and put that card on top.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        MWONVULI_BEAST_TRACKER,
        "Mwonvuli Beast Tracker",
        "{1}{G}{G}",
        &["Human", "Scout"],
        2,
        1,
    )
    .with_ability(
        // Rule 701.23a: search, reveal; the library is shuffled before the
        // card goes on top.
        Ability::when_enters(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .any_of(vec![
                    any().with_keyword(Keyword::Deathtouch),
                    any().with_keyword(Keyword::Hexproof),
                    any().with_keyword(Keyword::Reach),
                    any().with_keyword(Keyword::Trample),
                ]),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::TopOfLibrary,
        })
        .with_text("When this creature enters, search your library for a creature card with deathtouch, hexproof, reach, or trample and reveal it. Shuffle and put that card on top."),
    )
}
