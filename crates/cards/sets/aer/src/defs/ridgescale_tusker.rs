use crate::helpers::*;
use crate::ids::RIDGESCALE_TUSKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Ridgescale Tusker: When this creature enters, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDGESCALE_TUSKER,
        "Ridgescale Tusker",
        "{3}{G}{G}",
        &["Pangolin", "Beast"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control().other(),
        )))
        .with_text(
            "When this creature enters, put a +1/+1 counter on each other creature you control.",
        ),
    )
}
