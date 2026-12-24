use crate::helpers::*;
use crate::ids::LIVING_LIGHTNING_CHARGED_UP;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Living Lightning, Charged Up: Flying
// Haste
// At the beginning of combat on your turn, another target creature you control gets +1/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_LIGHTNING_CHARGED_UP,
        "Living Lightning, Charged Up",
        "{4}{R}",
        &["Elemental", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().other()],
            pump_and_grant(0, 1, 0, Haste),
        )
        .with_text("At the beginning of combat on your turn, another target creature you control gets +1/+0 and gains haste until end of turn."),
    )
}
