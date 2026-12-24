use crate::helpers::*;
use crate::ids::EARTH_ORIGIN_YAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Earth-Origin Yak: When this creature enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_ORIGIN_YAK,
        "Earth-Origin Yak",
        "{3}{W}",
        &["Ox"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(pump_team(1, 1)).with_text(
            "When this creature enters, creatures you control get +1/+1 until end of turn.",
        ),
    )
}
