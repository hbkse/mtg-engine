use crate::helpers::*;
use crate::ids::PERILOUS_FORAYS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Perilous Forays: {1}, Sacrifice a creature: Search your library for a land card with a basic land type, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let mut filter = ObjectFilter::card_in_library().with_type(CardType::Land);
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        filter = filter.subtype(t);
    }
    CardDefinition::enchantment(PERILOUS_FORAYS, "Perilous Forays", "{3}{G}{G}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::search_library(filter, 1, CardDestination::BattlefieldTapped),
        )
        .with_text("{1}, Sacrifice a creature: Search your library for a land card with a basic land type, put it onto the battlefield tapped, then shuffle."),
    )
}
