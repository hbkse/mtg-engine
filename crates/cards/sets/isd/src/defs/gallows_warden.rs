use crate::helpers::*;
use crate::ids::GALLOWS_WARDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gallows Warden: Flying
// Other Spirit creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLOWS_WARDEN,
        "Gallows Warden",
        "{4}{W}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Spirit").other(),
        0,
        1,
    ))
}
