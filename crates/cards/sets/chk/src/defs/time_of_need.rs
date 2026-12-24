use crate::ids::TIME_OF_NEED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Time of Need: Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIME_OF_NEED, "Time of Need", "{1}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .supertype(Supertype::Legendary),
            1,
            CardDestination::Hand,
        ),
    )
}
