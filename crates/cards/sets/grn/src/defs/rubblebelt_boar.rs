use crate::ids::RUBBLEBELT_BOAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Rubblebelt Boar: When this creature enters, target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBELT_BOAR,
        "Rubblebelt Boar",
        "{3}{R}",
        &["Boar"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("When this creature enters, target creature gets +2/+0 until end of turn."),
    )
}
