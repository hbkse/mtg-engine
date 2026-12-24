use crate::helpers::*;
use crate::ids::MIKAEUS_THE_LUNARCH;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mikaeus, the Lunarch: Mikaeus enters with X +1/+1 counters on it.
// {T}: Put a +1/+1 counter on Mikaeus.
// {T}, Remove a +1/+1 counter from Mikaeus: Put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIKAEUS_THE_LUNARCH, "Mikaeus, the Lunarch", "{X}{W}", &["Human", "Cleric"], 0, 0)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(Ability::activated(
            vec![Cost::Tap],
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("{T}: Put a +1/+1 counter on Mikaeus."))
        .with_ability(Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control().other()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("{T}, Remove a +1/+1 counter from Mikaeus: Put a +1/+1 counter on each other creature you control."))
}
