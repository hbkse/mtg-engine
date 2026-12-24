use crate::helpers::*;
use crate::ids::SHERIFF_OF_SAFE_PASSAGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sheriff of Safe Passage: This creature enters with a +1/+1 counter on it plus an additional +1/+1 counter on it for each other creature you control.
// Plot {1}{W} (You may pay {1}{W} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHERIFF_OF_SAFE_PASSAGE,
        "Sheriff of Safe Passage",
        "{2}{W}",
        &["Human", "Knight"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Plus(Box::new(count(creatures_you_control().other())), 1),
        condition: None,
    }))
    .with_ability(Ability::plot("{1}{W}"))
}
