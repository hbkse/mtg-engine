use crate::helpers::*;
use crate::ids::RAMOSIAN_COMMANDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Ramosian Commander: {6}, {T}: Search your library for a Rebel permanent card with mana value 5 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMOSIAN_COMMANDER, "Ramosian Commander", "{2}{W}{W}", &["Human", "Rebel"], 2, 4)
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Rebel")
                        .max_mana_value(5),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{6}, {T}: Search your library for a Rebel permanent card with mana value 5 or less, put it onto the battlefield, then shuffle."),
        )
}
