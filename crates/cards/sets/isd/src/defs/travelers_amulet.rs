use crate::helpers::*;
use crate::ids::TRAVELERS_AMULET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Traveler's Amulet: {1}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRAVELERS_AMULET, "Traveler's Amulet", "{1}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("{1}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
