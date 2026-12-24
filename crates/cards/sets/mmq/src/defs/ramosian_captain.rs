use crate::helpers::*;
use crate::ids::RAMOSIAN_CAPTAIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Ramosian Captain: First strike
// {5}, {T}: Search your library for a Rebel permanent card with mana value 4 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMOSIAN_CAPTAIN, "Ramosian Captain", "{1}{W}{W}", &["Human", "Rebel"], 2, 2)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Rebel")
                        .max_mana_value(4),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{5}, {T}: Search your library for a Rebel permanent card with mana value 4 or less, put it onto the battlefield, then shuffle."),
        )
}
