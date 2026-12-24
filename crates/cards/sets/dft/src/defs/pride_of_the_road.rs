use crate::helpers::*;
use crate::ids::PRIDE_OF_THE_ROAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Pride of the Road: Vigilance
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — At the beginning of combat on your turn, target creature or Vehicle you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIDE_OF_THE_ROAD,
        "Pride of the Road",
        "{3}{W}",
        &["Zombie", "Cat", "Warrior"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creature_or_vehicle().you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("Max speed — At the beginning of combat on your turn, target creature or Vehicle you control gains double strike until end of turn."),
    ))
}
