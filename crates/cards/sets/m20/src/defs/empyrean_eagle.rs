use crate::helpers::*;
use crate::ids::EMPYREAN_EAGLE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Empyrean Eagle: Flying. Other creatures you control with flying get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPYREAN_EAGLE,
        "Empyrean Eagle",
        "{1}{W}{U}",
        &["Bird", "Spirit"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::anthem(
        creatures_you_control().with_keyword(Flying).other(),
        1,
        1,
    ))
}
