use crate::helpers::*;
use crate::ids::THUNDERBLUST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Thunderblust: Haste
// This creature has trample as long as it has a -1/-1 counter on it.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERBLUST,
        "Thunderblust",
        "{2}{R}{R}{R}",
        &["Elemental"],
        7,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().with_counter(CounterKind::MinusOneMinusOne),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
    .with_ability(Ability::persist())
}
