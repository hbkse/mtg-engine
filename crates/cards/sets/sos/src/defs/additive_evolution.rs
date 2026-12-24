use crate::helpers::*;
use crate::ids::ADDITIVE_EVOLUTION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Additive Evolution: When this enchantment enters, create a 0/0 green and blue Fractal creature token. Put three +1/+1 counters on it.
// At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. It gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ADDITIVE_EVOLUTION, "Additive Evolution", "{3}{G}{G}")
        .with_ability(
            Ability::when_enters(fractal_with_counters(Amount::Fixed(3)))
                .with_text("When this enchantment enters, create a 0/0 green and blue Fractal creature token. Put three +1/+1 counters on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(Objects::Target(0), Vigilance),
                ]),
            )
            .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. It gains vigilance until end of turn."),
        )
}
