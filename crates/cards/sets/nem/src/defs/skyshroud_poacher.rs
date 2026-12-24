use crate::helpers::*;
use crate::ids::SKYSHROUD_POACHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Skyshroud Poacher: {3}, {T}: Search your library for an Elf permanent card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_POACHER,
        "Skyshroud Poacher",
        "{2}{G}{G}",
        &["Human", "Rebel"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library).subtype("Elf"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{3}, {T}: Search your library for an Elf permanent card, put it onto the battlefield, then shuffle."),
    )
}
