use crate::helpers::*;
use crate::ids::FROSTBRIDGE_GUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Frostbridge Guard: {2}{W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROSTBRIDGE_GUARD,
        "Frostbridge Guard",
        "{1}{W}",
        &["Elemental", "Soldier"],
        2,
        2,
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
