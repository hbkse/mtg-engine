use crate::ids::BLACKSNAG_BUZZARD;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Blacksnag Buzzard: Flying
// This creature enters with a +1/+1 counter on it if a creature died this turn.
// Plot {1}{B} (You may pay {1}{B} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACKSNAG_BUZZARD,
        "Blacksnag Buzzard",
        "{2}{B}",
        &["Bird"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::creature_died_this_turn()),
    }))
    .with_ability(Ability::plot("{1}{B}"))
}
