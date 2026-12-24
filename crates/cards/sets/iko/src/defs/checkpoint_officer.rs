use crate::helpers::*;
use crate::ids::CHECKPOINT_OFFICER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Checkpoint Officer: {1}{W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHECKPOINT_OFFICER,
        "Checkpoint Officer",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}: Tap target creature."),
    )
}
