use crate::ids::MOUNTED_DREADKNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mounted Dreadknight: Trample
// This creature enters with a +1/+1 counter on it if an opponent lost life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOUNTED_DREADKNIGHT,
        "Mounted Dreadknight",
        "{4}{R}",
        &["Vampire", "Knight"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::opponent_lost_life_this_turn()),
    }))
}
