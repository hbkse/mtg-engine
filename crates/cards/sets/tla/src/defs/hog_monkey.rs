use crate::helpers::*;
use crate::ids::HOG_MONKEY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Hog-Monkey: At the beginning of combat on your turn, target creature you control with a +1/+1 counter on it gains menace until end of turn. (It can't be blocked except by two or more creatures.)
// Exhaust — {5}: Put two +1/+1 counters on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOG_MONKEY, "Hog-Monkey", "{2}{B}", &["Boar", "Monkey"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(
                    creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
            )
            .with_text("At the beginning of combat on your turn, target creature you control with a +1/+1 counter on it gains menace until end of turn."),
        )
        .with_ability(
            Ability::exhaust(
                vec![Cost::Mana(cost("{5}"))],
                vec![],
                Effect::plus_one_counters_on_self(2),
                false,
            )
            .with_text("Exhaust — {5}: Put two +1/+1 counters on this creature."),
        )
}
