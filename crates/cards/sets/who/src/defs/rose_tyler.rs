use crate::helpers::*;
use crate::ids::ROSE_TYLER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rose Tyler: Rose Tyler gets +1/+1 for each time counter on it.
// Bad Wolf — Whenever Rose Tyler attacks, put a time counter on it for each suspended card you own and each other permanent you control with a time counter on it.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROSE_TYLER, "Rose Tyler", "{1}{W}", &["Human"], 2, 2)
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: time_counters(),
        toughness: time_counters(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::time(),
                count: count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::suspended().you_own(),
                    ObjectFilter::permanent()
                        .you_control()
                        .other()
                        .with_counter(CounterKind::time()),
                ])),
            },
        )
        .with_text("Bad Wolf — Whenever Rose Tyler attacks, put a time counter on it for each suspended card you own and each other permanent you control with a time counter on it."),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}

fn time_counters() -> Amount {
    Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::time()),
    }
}
