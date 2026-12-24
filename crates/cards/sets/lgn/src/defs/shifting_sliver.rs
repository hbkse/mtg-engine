use crate::helpers::*;
use crate::ids::SHIFTING_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Shifting Sliver: Slivers can't be blocked except by Slivers.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIFTING_SLIVER,
        "Shifting Sliver",
        "{3}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(restricted(
        of_type("Sliver"),
        Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Sliver")),
    ))
}
