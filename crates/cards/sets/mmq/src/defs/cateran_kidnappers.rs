use crate::helpers::*;
use crate::ids::CATERAN_KIDNAPPERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Cateran Kidnappers: {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATERAN_KIDNAPPERS, "Cateran Kidnappers", "{2}{B}{B}", &["Human", "Mercenary"], 4, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Mercenary")
                        .max_mana_value(3),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
        )
}
