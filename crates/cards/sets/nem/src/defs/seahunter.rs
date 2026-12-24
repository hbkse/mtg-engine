use crate::helpers::*;
use crate::ids::SEAHUNTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Seahunter: {3}, {T}: Search your library for a Merfolk permanent card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEAHUNTER,
        "Seahunter",
        "{2}{U}{U}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library).subtype("Merfolk"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{3}, {T}: Search your library for a Merfolk permanent card, put it onto the battlefield, then shuffle."),
    )
}
