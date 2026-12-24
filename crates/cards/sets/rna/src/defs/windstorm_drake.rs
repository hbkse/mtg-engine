use crate::helpers::*;
use crate::ids::WINDSTORM_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Windstorm Drake: Flying
// Other creatures you control with flying get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDSTORM_DRAKE,
        "Windstorm Drake",
        "{4}{U}",
        &["Drake"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        creatures_you_control()
            .other()
            .with_keyword(Keyword::Flying),
        1,
        0,
    ))
}
