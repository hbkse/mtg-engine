use crate::ids::ARCTIC_MERFOLK;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Arctic Merfolk: Kicker—Return a creature you control to its owner's hand. (You may return a creature you control to its owner's hand in addition to any other costs as you cast this spell.)
// If this creature was kicked, it enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCTIC_MERFOLK,
        "Arctic Merfolk",
        "{1}{U}",
        &["Merfolk"],
        1,
        1,
    )
    .with_ability(Ability::kicker_with(vec![Cost::return_permanent(
        ObjectFilter::creature().you_control(),
    )]))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::Kicked),
    }))
}
