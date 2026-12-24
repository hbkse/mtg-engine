use crate::helpers::*;
use crate::ids::EARTHSHAKER_GIANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Earthshaker Giant: Trample
// When this creature enters, other creatures you control get +3/+3 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHSHAKER_GIANT,
        "Earthshaker Giant",
        "{4}{G}{G}",
        &["Giant", "Druid"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(pump_and_grant(
            Objects::Matching(creatures_you_control().other()),
            3,
            3,
            Keyword::Trample,
        ))
        .with_text("When this creature enters, other creatures you control get +3/+3 and gain trample until end of turn."),
    )
}
