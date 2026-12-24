use crate::ids::MYSTICAL_TEACHINGS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Mystical Teachings: Search your library for an instant card or a card with flash, reveal it, put it into your hand, then shuffle. Flashback {5}{B}
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTICAL_TEACHINGS, "Mystical Teachings", "{3}{U}")
        .with_ability(Ability::flashback("{5}{B}"))
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().with_type(Instant),
                    ObjectFilter::card_in_library().with_keyword(Flash),
                ]),
                1,
                CardDestination::Hand,
            ),
        )
}
