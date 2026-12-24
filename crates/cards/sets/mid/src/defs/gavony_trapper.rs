use crate::helpers::*;
use crate::ids::GAVONY_TRAPPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gavony Trapper: {2}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAVONY_TRAPPER,
        "Gavony Trapper",
        "{W}",
        &["Human", "Soldier"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}, {T}: Tap target creature."),
    )
}
