use crate::helpers::*;
use crate::ids::CLOUDSHREDDER_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Cloudshredder Sliver: Sliver creatures you control have flying and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDSHREDDER_SLIVER,
        "Cloudshredder Sliver",
        "{R}{W}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Sliver"),
        Keyword::Flying,
    ))
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Sliver"),
        Keyword::Haste,
    ))
}
