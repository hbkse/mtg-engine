use crate::helpers::*;
use crate::ids::SPORECROWN_THALLID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sporecrown Thallid: Each other creature you control that's a Fungus or Saproling gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPORECROWN_THALLID,
        "Sporecrown Thallid",
        "{1}{G}",
        &["Fungus"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control()
            .other()
            .subtype("Fungus")
            .subtype("Saproling"),
        1,
        1,
    ))
}
