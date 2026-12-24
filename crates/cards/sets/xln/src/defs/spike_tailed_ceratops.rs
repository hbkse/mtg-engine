use crate::ids::SPIKE_TAILED_CERATOPS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Spike-Tailed Ceratops: This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKE_TAILED_CERATOPS,
        "Spike-Tailed Ceratops",
        "{4}{G}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
}
