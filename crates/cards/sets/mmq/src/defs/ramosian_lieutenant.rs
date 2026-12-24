use crate::helpers::*;
use crate::ids::RAMOSIAN_LIEUTENANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Ramosian Lieutenant: {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMOSIAN_LIEUTENANT, "Ramosian Lieutenant", "{1}{W}", &["Human", "Rebel"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Rebel")
                        .max_mana_value(3),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
        )
}
