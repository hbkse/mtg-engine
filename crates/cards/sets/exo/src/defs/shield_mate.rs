use crate::ids::SHIELD_MATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shield Mate: Sacrifice this creature: Target creature gets +0/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIELD_MATE,
        "Shield Mate",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 0, 4),
        )
        .with_text("Sacrifice this creature: Target creature gets +0/+4 until end of turn."),
    )
}
