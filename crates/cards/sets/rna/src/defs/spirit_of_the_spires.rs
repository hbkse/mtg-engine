use crate::helpers::*;
use crate::ids::SPIRIT_OF_THE_SPIRES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Spirit of the Spires: Flying
// Other creatures you control with flying get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_OF_THE_SPIRES,
        "Spirit of the Spires",
        "{3}{W}",
        &["Spirit"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        creatures_you_control()
            .other()
            .with_keyword(Keyword::Flying),
        0,
        1,
    ))
}
