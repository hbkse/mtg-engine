use crate::helpers::*;
use crate::ids::GALLIA_THE_MERRYMAKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gallia, the Merrymaker: Haste. Each other creature you control with a +1/+1 counter on it has haste. {1}{R}, {T}: Put a +1/+1 counter on target creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLIA_THE_MERRYMAKER,
        "Gallia, the Merrymaker",
        "{1}{R}",
        &["Satyr"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(Ability::grant(
        creatures_you_control()
            .other()
            .with_counter(CounterKind::PlusOnePlusOne),
        Haste,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().entered_zone_this_turn(),
            )],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{1}{R}, {T}: Put a +1/+1 counter on target creature that entered this turn."),
    )
}
