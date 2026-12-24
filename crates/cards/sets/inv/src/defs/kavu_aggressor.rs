use crate::ids::KAVU_AGGRESSOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kavu Aggressor: Kicker {4}
// This creature can't block.
// If this creature was kicked, it enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_AGGRESSOR, "Kavu Aggressor", "{2}{R}", &["Kavu"], 3, 2)
        .with_ability(Ability::kicker("{4}"))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: Some(Condition::Kicked),
        }))
}
