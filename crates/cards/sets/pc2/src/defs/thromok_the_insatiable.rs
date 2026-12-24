use crate::ids::THROMOK_THE_INSATIABLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Thromok the Insatiable: Devour X, where X is the number of creatures devoured this way (As this creature enters, you may sacrifice any number of creatures. It enters with X +1/+1 counters on it for each of those creatures.)
pub fn card() -> CardDefinition {
    let devoured = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Devoured(ObjectFilter::creature()),
    };
    CardDefinition::creature(
        THROMOK_THE_INSATIABLE,
        "Thromok the Insatiable",
        "{3}{R}{G}",
        &["Hellion"],
        0,
        0,
    )
    .legendary()
    // Rule 702.82a: X counters for each of the X creatures: X times X.
    .with_ability(Ability::devour(0))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Product(Box::new(devoured()), Box::new(devoured())),
        condition: None,
    }))
}
