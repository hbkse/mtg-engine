use crate::helpers::*;
use crate::ids::EMBERETH_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Embereth Paladin: Haste
// Adamant — If at least three red mana was spent to cast this spell, this creature enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERETH_PALADIN,
        "Embereth Paladin",
        "{3}{R}",
        &["Human", "Knight"],
        4,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(adamant(ManaType::Red)),
    }))
}
