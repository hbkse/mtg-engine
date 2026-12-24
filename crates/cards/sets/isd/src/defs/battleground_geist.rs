use crate::helpers::*;
use crate::ids::BATTLEGROUND_GEIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Battleground Geist: Flying
// Other Spirit creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEGROUND_GEIST,
        "Battleground Geist",
        "{4}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Spirit").other(),
        1,
        0,
    ))
}
