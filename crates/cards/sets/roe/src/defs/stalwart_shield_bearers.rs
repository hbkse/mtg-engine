use crate::helpers::*;
use crate::ids::STALWART_SHIELD_BEARERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Stalwart Shield-Bearers: Defender
// Other creatures you control with defender get +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALWART_SHIELD_BEARERS,
        "Stalwart Shield-Bearers",
        "{1}{W}",
        &["Human", "Soldier"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::anthem(
        creatures_you_control()
            .other()
            .with_keyword(Keyword::Defender),
        0,
        2,
    ))
}
