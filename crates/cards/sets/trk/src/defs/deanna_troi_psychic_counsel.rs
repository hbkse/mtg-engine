use crate::helpers::*;
use crate::ids::DEANNA_TROI_PSYCHIC_COUNSEL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;

// Deanna Troi, Psychic Counsel: Other creatures you control enter with an additional +1/+1 counter on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEANNA_TROI_PSYCHIC_COUNSEL,
        "Deanna Troi, Psychic Counsel",
        "{1}{W}",
        &["Betazoid", "Human", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
}
