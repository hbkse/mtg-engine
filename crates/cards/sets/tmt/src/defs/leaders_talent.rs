use crate::helpers::*;
use crate::ids::LEADERS_TALENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Leader's Talent: (Gain the next level as a sorcery to add its ability.)
// Whenever you attack, put a +1/+1 counter on target attacking creature.
// {2}{W}: Level 2
// Whenever a creature you control leaves the battlefield, if it had a counter on it, you gain 2 life.
// {3}{W}: Level 3
// Whenever you cast a spell, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::class(LEADERS_TALENT, "Leader's Talent", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you attack, put a +1/+1 counter on target attacking creature."),
        )
        .class_level(
            2,
            "{2}{W}",
            // "If it had a counter on it": judged as it last existed on
            // the battlefield (rule 603.10a), which can't change before
            // the ability resolves.
            vec![
                Ability::triggered(
                    Trigger::leaves_battlefield(creatures_you_control().with_any_counter()),
                    vec![],
                    Effect::gain_life(2),
                )
                .with_text("Whenever a creature you control leaves the battlefield, if it had a counter on it, you gain 2 life."),
            ],
        )
        .class_level(
            3,
            "{3}{W}",
            vec![
                Ability::triggered(
                    Trigger::you_cast(ObjectFilter::spell()),
                    vec![],
                    Effect::PutCounters {
                        on: Objects::Matching(creatures_you_control()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                )
                .with_text("Whenever you cast a spell, put a +1/+1 counter on each creature you control."),
            ],
        )
}
