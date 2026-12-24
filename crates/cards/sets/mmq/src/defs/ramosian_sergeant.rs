use crate::helpers::*;
use crate::ids::RAMOSIAN_SERGEANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Ramosian Sergeant: {3}, {T}: Search your library for a Rebel permanent card with mana value 2 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMOSIAN_SERGEANT, "Ramosian Sergeant", "{W}", &["Human", "Rebel"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Rebel")
                        .max_mana_value(2),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{3}, {T}: Search your library for a Rebel permanent card with mana value 2 or less, put it onto the battlefield, then shuffle."),
        )
}
