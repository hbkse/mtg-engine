use crate::helpers::*;
use crate::ids::VANTRESS_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vantress Paladin: Flying
// Adamant — If at least three blue mana was spent to cast this spell, this creature enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VANTRESS_PALADIN,
        "Vantress Paladin",
        "{3}{U}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(adamant(ManaType::Blue)),
    }))
}
