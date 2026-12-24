use crate::ids::PHYREXIAN_SCUTA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Scuta: Kicker—Pay 3 life. (You may pay 3 life in addition to any other costs as you cast this spell.)
// If this creature was kicked, it enters with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_SCUTA,
        "Phyrexian Scuta",
        "{3}{B}",
        &["Phyrexian", "Zombie"],
        3,
        3,
    )
    .with_ability(Ability::kicker_with(vec![Cost::PayLife(3)]))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Kicked),
    }))
}
