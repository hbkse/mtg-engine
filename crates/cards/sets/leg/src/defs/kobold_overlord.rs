use crate::ids::KOBOLD_OVERLORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kobold Overlord: First strike
// Other Kobold creatures you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOBOLD_OVERLORD,
        "Kobold Overlord",
        "{1}{R}",
        &["Kobold"],
        1,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .subtype("Kobold")
            .you_control()
            .other(),
        Keyword::FirstStrike,
    ))
}
