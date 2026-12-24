use crate::helpers::*;
use crate::ids::CHAOS_TERMINATOR_LORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Chaos Terminator Lord: Lord of Chaos — At the beginning of combat on your turn, another target creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAOS_TERMINATOR_LORD,
        "Chaos Terminator Lord",
        "{3}{R}",
        &["Astartes", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("Lord of Chaos — At the beginning of combat on your turn, another target creature you control gains double strike until end of turn."),
    )
}
