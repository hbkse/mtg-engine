use crate::helpers::*;
use crate::ids::ON_THE_SHOULDERS_OF_GIANTS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// On the Shoulders of Giants: Historic creatures you control have flying. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        ON_THE_SHOULDERS_OF_GIANTS,
        "On the Shoulders of Giants",
        "{2}{U}",
    )
    .with_ability(Ability::grant(
        creatures_you_control().historic(),
        Keyword::Flying,
    ))
}
