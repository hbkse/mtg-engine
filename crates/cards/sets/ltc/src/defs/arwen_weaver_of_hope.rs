use crate::helpers::*;
use crate::ids::ARWEN_WEAVER_OF_HOPE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Arwen, Weaver of Hope: Each other creature you control enters with a number of additional +1/+1 counters on it equal to Arwen's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARWEN_WEAVER_OF_HOPE,
        "Arwen, Weaver of Hope",
        "{1}{G}{G}",
        &["Elf", "Noble"],
        2,
        1,
    )
    .legendary()
    // Rule 614.1c: her toughness as the creature enters.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Toughness,
        },
        condition: None,
    }))
}
