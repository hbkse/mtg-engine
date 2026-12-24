use crate::helpers::*;
use crate::ids::GALERIDER_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Galerider Sliver: Sliver creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALERIDER_SLIVER,
        "Galerider Sliver",
        "{U}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Sliver"),
        Flying,
    ))
}
