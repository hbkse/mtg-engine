use crate::helpers::*;
use crate::ids::FUME_SPITTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Fume Spitter: Sacrifice this creature: Put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUME_SPITTER,
        "Fume Spitter",
        "{B}",
        &["Phyrexian", "Horror"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Sacrifice this creature: Put a -1/-1 counter on target creature."),
    )
}
