use crate::ids::WATCHER_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Watcher Sliver: All Sliver creatures get +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_SLIVER,
        "Watcher Sliver",
        "{3}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Sliver"),
        0,
        2,
    ))
}
