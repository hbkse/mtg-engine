use crate::ids::SADDLEBACK_LAGAC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Saddleback Lagac: When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SADDLEBACK_LAGAC,
        "Saddleback Lagac",
        "{3}{G}",
        &["Lizard"],
        3,
        1,
    )
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(2))
}
