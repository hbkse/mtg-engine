use crate::helpers::*;
use crate::ids::ARDENVALE_PALADIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ardenvale Paladin: Adamant — If at least three white mana was spent to cast this spell, this creature enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENVALE_PALADIN,
        "Ardenvale Paladin",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(adamant(ManaType::White)),
    }))
}
