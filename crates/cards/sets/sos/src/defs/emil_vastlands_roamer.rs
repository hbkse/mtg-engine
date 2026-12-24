use crate::helpers::*;
use crate::ids::EMIL_VASTLANDS_ROAMER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Emil, Vastlands Roamer: Creatures you control with +1/+1 counters on them have trample.
// {4}{G}, {T}: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMIL_VASTLANDS_ROAMER, "Emil, Vastlands Roamer", "{2}{G}", &["Elf", "Druid"], 3, 3)
        .legendary()
        .with_ability(Ability::grant(
            creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            Trample,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{G}"), Cost::Tap],
                vec![],
                fractal_with_counters(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().with_type(Land).you_control()),
                    what: Aggregate::DistinctNames,
                }),
            )
            .with_text("{4}{G}, {T}: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of differently named lands you control."),
        )
}
