use crate::helpers::*;
use crate::ids::GEM_OF_BECOMING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Gem of Becoming: {3}, {T}, Sacrifice this artifact: Search your library for an Island card, a Swamp card, and a Mountain card. Reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GEM_OF_BECOMING, "Gem of Becoming", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            // Rule 701.23h: one search, each card matching a different one.
            Effect::search_library_for_each(
                ["Island", "Swamp", "Mountain"]
                    .iter()
                    .map(|t| ObjectFilter::card_in_library().subtype(t))
                    .collect(),
                CardDestination::Hand,
            ),
        )
        .with_text("{3}, {T}, Sacrifice this artifact: Search your library for an Island card, a Swamp card, and a Mountain card. Reveal those cards, put them into your hand, then shuffle."),
    )
}
