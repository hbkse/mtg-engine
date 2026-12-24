use crate::helpers::*;
use crate::ids::EVOLUTION_VAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Evolution Vat: {3}, {T}: Tap target creature and put a +1/+1 counter on it. Until end of turn, that creature gains "{2}{G}{U}: Double the number of +1/+1 counters on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EVOLUTION_VAT, "Evolution Vat", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::activated(
                        vec![mana("{2}{G}{U}")],
                        vec![],
                        Effect::DoubleCounters {
                            on: Objects::This,
                            counter: Some(CounterKind::PlusOnePlusOne),
                        },
                    )
                    .with_text("{2}{G}{U}: Double the number of +1/+1 counters on this creature."),
                ),
            ]),
        )
        .with_text("{3}, {T}: Tap target creature and put a +1/+1 counter on it. Until end of turn, that creature gains \"{2}{G}{U}: Double the number of +1/+1 counters on this creature.\""),
    )
}
