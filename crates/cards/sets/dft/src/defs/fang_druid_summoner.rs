use crate::ids::FANG_DRUID_SUMMONER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fang-Druid Summoner: Reach
// When this creature enters, you may search your library and/or graveyard for a creature card with no abilities, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANG_DRUID_SUMMONER,
        "Fang-Druid Summoner",
        "{3}{G}",
        &["Ape", "Druid"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            // Rules 608.2d, 701.23a: the library, the graveyard or both;
            // only a library searched is shuffled. Rule 113.1: a card's
            // abilities there are its printed ones.
            effect: Box::new(Effect::search_and_or(
                vec![CardSource::Library, CardSource::Graveyard],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Creature)
                        .with_no_abilities(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this creature enters, you may search your library and/or graveyard for a creature card with no abilities, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
