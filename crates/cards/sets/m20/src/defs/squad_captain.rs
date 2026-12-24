use crate::helpers::*;
use crate::ids::SQUAD_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Squad Captain: Vigilance (Attacking doesn't cause this creature to tap.)
// This creature enters with a +1/+1 counter on it for each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUAD_CAPTAIN,
        "Squad Captain",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    // Rule 614.1c: counted as it enters.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(creatures_you_control().other()),
        condition: None,
    }))
}
