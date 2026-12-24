use crate::helpers::*;
use crate::ids::SURVIVAL_OF_THE_FITTEST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Survival of the Fittest: {G}, Discard a creature card: Search your library for a creature card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SURVIVAL_OF_THE_FITTEST, "Survival of the Fittest", "{1}{G}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::DiscardMatching(
                        ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    ),
                ],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Creature),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("{G}, Discard a creature card: Search your library for a creature card, reveal that card, put it into your hand, then shuffle."),
        )
}
