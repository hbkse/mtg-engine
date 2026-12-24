use crate::helpers::*;
use crate::ids::LOCTHWAIN_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Locthwain Paladin: Menace
// Adamant — If at least three black mana was spent to cast this spell, this creature enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOCTHWAIN_PALADIN,
        "Locthwain Paladin",
        "{3}{B}",
        &["Human", "Knight"],
        3,
        2,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(adamant(ManaType::Black)),
    }))
}
