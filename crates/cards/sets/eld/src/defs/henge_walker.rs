use crate::helpers::*;
use crate::ids::HENGE_WALKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Henge Walker: Adamant — If at least three mana of the same color was spent to cast this spell, this creature enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HENGE_WALKER, "Henge Walker", "{3}", &["Golem"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: Some(adamant_any_color()),
        }))
}
