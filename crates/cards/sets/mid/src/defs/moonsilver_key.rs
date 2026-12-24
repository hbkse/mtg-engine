use crate::helpers::*;
use crate::ids::MOONSILVER_KEY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Moonsilver Key: {1}, {T}, Sacrifice this artifact: Search your library for an artifact card with a mana ability or a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOONSILVER_KEY, "Moonsilver Key", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Artifact)
                        .with_mana_ability(),
                    ObjectFilter::basic_land_card_in_library(),
                ]),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("{1}, {T}, Sacrifice this artifact: Search your library for an artifact card with a mana ability or a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
