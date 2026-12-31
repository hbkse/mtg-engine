use crate::helpers::*;
use crate::ids::KRATOS_STOIC_FATHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Kratos, Stoic Father: Whenever you attack with one or more Gods and whenever a God dies, you get an experience counter.
// At the beginning of your end step, put a number of +1/+1 counters on target creature equal to the number of experience counters you have.
// Partner—Father & son (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KRATOS_STOIC_FATHER, "Kratos, Stoic Father", "{2}{R}{W}", &["God", "Warrior"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            // "A God": a permanent of that type, creature or not (109.2).
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("God"), 1),
                    Trigger::dies(ObjectFilter::permanent().subtype("God")),
                ]),
                vec![],
                Effect::experience(PlayerRef::Controller, 1),
            )
            .with_text("Whenever you attack with one or more Gods and whenever a God dies, you get an experience counter."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::experience(PlayerRef::Controller),
                },
            )
            .with_text("At the beginning of your end step, put a number of +1/+1 counters on target creature equal to the number of experience counters you have."),
        )
}
