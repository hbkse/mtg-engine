use crate::ids::BONESPLITTER_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bonesplitter Sliver: All Sliver creatures get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONESPLITTER_SLIVER,
        "Bonesplitter Sliver",
        "{3}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Sliver"),
        2,
        0,
    ))
}
