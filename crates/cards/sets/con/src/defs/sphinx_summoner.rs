use crate::ids::SPHINX_SUMMONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sphinx Summoner: Flying
// When this creature enters, you may search your library for an artifact creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPHINX_SUMMONER, "Sphinx Summoner", "{3}{U}{B}", &["Sphinx"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .with(Predicate::Type(vec![CardType::Artifact])),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature enters, you may search your library for an artifact creature card, reveal it, put it into your hand, then shuffle."),
        )
}
