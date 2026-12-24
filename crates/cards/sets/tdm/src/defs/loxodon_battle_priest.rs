use crate::helpers::*;
use crate::ids::LOXODON_BATTLE_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Loxodon Battle Priest: At the beginning of combat on your turn, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_BATTLE_PRIEST,
        "Loxodon Battle Priest",
        "{4}{W}",
        &["Elephant", "Cleric"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_one(Objects::Target(0), 1),
        )
        .with_text(
            "At the beginning of combat on your turn, put a +1/+1 counter on another target creature you control.",
        ),
    )
}
