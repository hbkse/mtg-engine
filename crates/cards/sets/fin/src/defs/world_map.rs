use crate::helpers::*;
use crate::ids::WORLD_MAP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// World Map: {1}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {3}, {T}, Sacrifice this artifact: Search your library for a land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WORLD_MAP, "World Map", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::Hand),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Land), 1, CardDestination::Hand),
            )
            .with_text("{3}, {T}, Sacrifice this artifact: Search your library for a land card, reveal it, put it into your hand, then shuffle."),
        )
}
