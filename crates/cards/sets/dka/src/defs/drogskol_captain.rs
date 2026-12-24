use crate::helpers::*;
use crate::ids::DROGSKOL_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Drogskol Captain: Flying
// Other Spirit creatures you control get +1/+1 and have hexproof. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROGSKOL_CAPTAIN,
        "Drogskol Captain",
        "{1}{W}{U}",
        &["Spirit", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        creatures_you_control().other().subtype("Spirit"),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        creatures_you_control().other().subtype("Spirit"),
        Keyword::Hexproof,
    ))
}
