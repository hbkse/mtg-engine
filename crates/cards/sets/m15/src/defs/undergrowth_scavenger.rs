use crate::helpers::*;
use crate::ids::UNDERGROWTH_SCAVENGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Undergrowth Scavenger: This creature enters with a number of +1/+1 counters on it equal to the number of creature cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERGROWTH_SCAVENGER,
        "Undergrowth Scavenger",
        "{3}{G}",
        &["Fungus", "Horror"],
        0,
        0,
    )
    // Rule 614.1c: a replacement effect on how it enters.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
        condition: None,
    }))
}
