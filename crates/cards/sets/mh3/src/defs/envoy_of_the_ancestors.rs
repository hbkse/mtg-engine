use crate::helpers::*;
use crate::ids::ENVOY_OF_THE_ANCESTORS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Envoy of the Ancestors: Outlast {W} ({W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Modified creatures you control have lifelink. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENVOY_OF_THE_ANCESTORS,
        "Envoy of the Ancestors",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::outlast("{W}"))
    // Rule 700.9.
    .with_ability(Ability::grant(
        creatures_you_control().modified(true),
        Keyword::Lifelink,
    ))
}
