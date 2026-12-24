use crate::ids::DISOWNED_ANCESTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Disowned Ancestor: Outlast {1}{B} ({1}{B}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISOWNED_ANCESTOR,
        "Disowned Ancestor",
        "{B}",
        &["Spirit", "Warrior"],
        0,
        4,
    )
    .with_ability(Ability::outlast("{1}{B}"))
}
