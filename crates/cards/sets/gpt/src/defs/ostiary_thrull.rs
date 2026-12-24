use crate::helpers::*;
use crate::ids::OSTIARY_THRULL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ostiary Thrull: {W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OSTIARY_THRULL,
        "Ostiary Thrull",
        "{3}{B}",
        &["Thrull"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
}
