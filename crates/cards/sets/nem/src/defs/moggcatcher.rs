use crate::helpers::*;
use crate::ids::MOGGCATCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Moggcatcher: {3}, {T}: Search your library for a Goblin permanent card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGGCATCHER, "Moggcatcher", "{2}{R}{R}", &["Human", "Mercenary"], 2, 2)
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library).subtype("Goblin"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{3}, {T}: Search your library for a Goblin permanent card, put it onto the battlefield, then shuffle."),
    )
}
