use crate::helpers::*;
use crate::ids::URDNAN_DROMOKA_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urdnan, Dromoka Warrior: When Urdnan enters, put a +1/+1 counter on target creature.
// Whenever you attack, target attacking creature with a +1/+1 counter on it gains first strike until end of turn. If that creature has two or more +1/+1 counters on it, it gains double strike until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URDNAN_DROMOKA_WARRIOR,
        "Urdnan, Dromoka Warrior",
        "{1}{W}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When Urdnan enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent()
                        .with_counters_at_least(CounterKind::PlusOnePlusOne, 2),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ),
        )
        .with_text("Whenever you attack, target attacking creature with a +1/+1 counter on it gains first strike until end of turn. If that creature has two or more +1/+1 counters on it, it gains double strike until end of turn instead."),
    )
}
