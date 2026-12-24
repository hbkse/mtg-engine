use crate::helpers::*;
use crate::ids::BLOODSPORE_THRINAX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Bloodspore Thrinax: Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
// Each other creature you control enters with an additional X +1/+1 counters on it, where X is the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSPORE_THRINAX,
        "Bloodspore Thrinax",
        "{2}{G}{G}",
        &["Lizard"],
        2,
        2,
    )
    .with_ability(Ability::devour(1))
    // Rules 614.1c, 614.12: those that enter at the same time as this
    // aren't covered.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        },
        condition: None,
    }))
}
