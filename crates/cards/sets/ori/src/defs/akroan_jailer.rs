use crate::helpers::*;
use crate::ids::AKROAN_JAILER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Akroan Jailer: {2}{W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROAN_JAILER,
        "Akroan Jailer",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}{W}, {T}: Tap target creature."),
    )
}
