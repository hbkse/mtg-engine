use crate::helpers::*;
use crate::ids::CATERAN_PERSUADER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Cateran Persuader: {1}, {T}: Search your library for a Mercenary permanent card with mana value 1 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATERAN_PERSUADER, "Cateran Persuader", "{B}{B}", &["Human", "Mercenary"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Mercenary")
                        .max_mana_value(1),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{1}, {T}: Search your library for a Mercenary permanent card with mana value 1 or less, put it onto the battlefield, then shuffle."),
        )
}
