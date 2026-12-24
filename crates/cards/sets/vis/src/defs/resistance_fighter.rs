use crate::ids::RESISTANCE_FIGHTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::TargetSpec;

// Resistance Fighter: Sacrifice this creature: Prevent all combat damage target creature would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESISTANCE_FIGHTER,
        "Resistance Fighter",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
        .with_text("Sacrifice this creature: Prevent all combat damage target creature would deal this turn."),
    )
}
