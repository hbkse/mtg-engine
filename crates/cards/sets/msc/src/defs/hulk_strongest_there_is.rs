use crate::helpers::*;
use crate::ids::HULK_STRONGEST_THERE_IS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hulk, Strongest There Is: Trample
// Hulk enters with a +1/+1 counter on him.
// At the beginning of your upkeep, double the number of +1/+1 counters on each Gamma creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HULK_STRONGEST_THERE_IS, "Hulk, Strongest There Is", "{2}{G}{G}", &["Gamma", "Berserker", "Hero"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::DoubleCounters {
                    on: Objects::Matching(creatures_you_control().subtype("Gamma")),
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
            )
            .with_text("At the beginning of your upkeep, double the number of +1/+1 counters on each Gamma creature you control."),
        )
}
