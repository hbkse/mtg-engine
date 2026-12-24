use crate::helpers::*;
use crate::ids::HAGRA_CONSTRICTOR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hagra Constrictor: This creature enters with two +1/+1 counters on it.
// Each creature you control with a +1/+1 counter on it has menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAGRA_CONSTRICTOR,
        "Hagra Constrictor",
        "{2}{B}",
        &["Snake"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(Ability::grant(
        creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        Menace,
    ))
}
