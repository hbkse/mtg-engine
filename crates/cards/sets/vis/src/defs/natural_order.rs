use crate::helpers::*;
use crate::ids::NATURAL_ORDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Natural Order: As an additional cost to cast this spell, sacrifice a green creature.
// Search your library for a green creature card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURAL_ORDER, "Natural Order", "{2}{G}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control().color(Color::Green),
        )))
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .color(Color::Green),
                1,
                CardDestination::Battlefield,
            ),
        )
}
