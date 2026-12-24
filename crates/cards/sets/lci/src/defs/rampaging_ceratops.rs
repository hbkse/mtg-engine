use crate::ids::RAMPAGING_CERATOPS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rampaging Ceratops: This creature can't be blocked except by three or more creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_CERATOPS,
        "Rampaging Ceratops",
        "{4}{R}",
        &["Dinosaur"],
        5,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(3),
    }))
}
