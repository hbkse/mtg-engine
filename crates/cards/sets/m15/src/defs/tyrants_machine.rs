use crate::helpers::*;
use crate::ids::TYRANTS_MACHINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tyrant's Machine: {4}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TYRANTS_MACHINE, "Tyrant's Machine", "{2}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{4}, {T}: Tap target creature."),
    )
}
