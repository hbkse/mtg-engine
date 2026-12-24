use crate::helpers::*;
use crate::ids::MOLECULAR_MODIFIER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Molecular Modifier: At the beginning of combat on your turn, target creature you control gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLECULAR_MODIFIER,
        "Molecular Modifier",
        "{2}{R}",
        &["Kavu", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            pump_and_grant(0, 1, 0, Keyword::FirstStrike),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +1/+0 and gains first strike until end of turn."),
    )
}
