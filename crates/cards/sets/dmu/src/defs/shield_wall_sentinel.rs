use crate::ids::SHIELD_WALL_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Shield-Wall Sentinel: Defender
// When this creature enters, you may search your library for a creature card with defender, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIELD_WALL_SENTINEL,
        "Shield-Wall Sentinel",
        "{4}",
        &["Golem"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Defender])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .with_keyword(Defender),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for a creature card with defender, reveal it, put it into your hand, then shuffle."),
    )
}
