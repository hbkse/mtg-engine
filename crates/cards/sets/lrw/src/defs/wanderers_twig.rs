use crate::helpers::*;
use crate::ids::WANDERERS_TWIG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wanderer's Twig: {1}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WANDERERS_TWIG, "Wanderer's Twig", "{1}").with_ability(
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
