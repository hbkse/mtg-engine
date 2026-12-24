use crate::ids::CACKLING_SLASHER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cackling Slasher: Deathtouch
// This creature enters with a +1/+1 counter on it if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CACKLING_SLASHER,
        "Cackling Slasher",
        "{3}{B}",
        &["Human", "Assassin"],
        3,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::creature_died_this_turn()),
    }))
}
