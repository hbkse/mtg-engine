use crate::helpers::*;
use crate::ids::SCOURGE_OF_FLEETS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Scourge of Fleets: When this creature enters, return each creature your opponents control with toughness X or less to its owner's hand, where X is the number of Islands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_OF_FLEETS,
        "Scourge of Fleets",
        "{5}{U}{U}",
        &["Kraken"],
        6,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::creature()
                .opponent_controls()
                // Found as the ability resolves.
                .max_toughness_amount(count(
                    ObjectFilter::permanent().subtype("Island").you_control(),
                )),
        )))
        .with_text("When this creature enters, return each creature your opponents control with toughness X or less to its owner's hand, where X is the number of Islands you control."),
    )
}
