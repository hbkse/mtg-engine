use crate::helpers::*;
use crate::ids::RHIZOME_LURCHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rhizome Lurcher: Undergrowth — This creature enters with a number of +1/+1 counters on it equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHIZOME_LURCHER,
        "Rhizome Lurcher",
        "{2}{B}{G}",
        &["Fungus", "Zombie"],
        2,
        2,
    )
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: undergrowth(),
        condition: None,
    }))
}
