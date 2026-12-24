use crate::helpers::*;
use crate::ids::EZURI_CLAW_OF_PROGRESS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Ezuri, Claw of Progress: Whenever a creature you control with power 2 or less enters, you get an experience counter.
// At the beginning of combat on your turn, put X +1/+1 counters on another target creature you control, where X is the number of experience counters you have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EZURI_CLAW_OF_PROGRESS, "Ezuri, Claw of Progress", "{2}{G}{U}", &["Phyrexian", "Elf", "Warrior"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().max_power(2)),
                vec![],
                Effect::experience(PlayerRef::Controller, 1),
            )
            .with_text("Whenever a creature you control with power 2 or less enters, you get an experience counter."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control().other()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::experience(PlayerRef::Controller),
                },
            )
            .with_text("At the beginning of combat on your turn, put X +1/+1 counters on another target creature you control, where X is the number of experience counters you have."),
        )
}
