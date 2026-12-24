use crate::helpers::*;
use crate::ids::COURT_OF_GARENBRIG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COURT_OF_GARENBRIG, "Court of Garenbrig", "{1}{G}{G}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::creature().divided_among_up_to(2, 2)],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::EachTarget,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Listings,
                    },
                    Effect::when(
                        Condition::you_are_the_monarch(),
                        Effect::DoubleCounters {
                            on: Objects::Matching(creatures_you_control()),
                            counter: Some(CounterKind::PlusOnePlusOne),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, distribute two +1/+1 counters among up to two target creatures. Then if you're the monarch, double the number of +1/+1 counters on each creature you control."),
        )
}
